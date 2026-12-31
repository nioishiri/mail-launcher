use std::path::{Path, PathBuf};

use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::auth;
use crate::error::{AppError, AppResult, to_command_error};
use crate::models::{
    AccountProfile, Bootstrap, MessageDetail, MessagePage, PageSource, SavedAttachment,
    SendMessageInput, SendResult, SyncResult,
};
use crate::state::AppState;
use crate::sync;

fn command<T>(result: AppResult<T>) -> Result<T, String> {
    result.map_err(to_command_error)
}

#[tauri::command]
pub fn bootstrap(state: State<'_, AppState>) -> Result<Bootstrap, String> {
    command((|| {
        if !state.tokens.is_signed_in()? {
            return Ok(Bootstrap {
                signed_in: false,
                account: None,
                labels: Vec::new(),
                messages: Vec::new(),
            });
        }
        let account = state.cache.get_primary_account()?;
        let labels = match &account {
            Some(account) => state.cache.get_labels(&account.email)?,
            None => Vec::new(),
        };
        let messages = match &account {
            Some(account) => state
                .cache
                .get_messages(&account.email, Some("INBOX"), 50)?,
            None => Vec::new(),
        };
        Ok(Bootstrap {
            signed_in: true,
            account,
            labels,
            messages,
        })
    })())
}

#[tauri::command]
pub async fn start_login(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AccountProfile, String> {
    let _guard = state
        .login_lock
        .try_lock()
        .map_err(|_| "Вход уже выполняется. Завершите его в браузере.".to_string())?;
    let result = async {
        let tokens = auth::perform_login(&app, &state.http).await?;
        state.tokens.save_tokens(&tokens)?;
        let profile = match state.provider.get_profile().await {
            Ok(profile) => profile,
            Err(error) => {
                let _ = state.tokens.clear_tokens();
                return Err(error);
            }
        };
        state.cache.upsert_account(&profile)?;
        Ok(profile)
    }
    .await;
    command(result)
}

#[tauri::command]
pub async fn logout(state: State<'_, AppState>) -> Result<(), String> {
    // Wait for any in-flight history check so it cannot repopulate the cache
    // after logout has wiped it.
    let _guard = state.sync_lock.lock().await;
    command((|| {
        state.tokens.clear_tokens()?;
        state.cache.clear_all()?;
        Ok(())
    })())
}

#[tauri::command]
pub async fn list_labels(state: State<'_, AppState>) -> Result<Vec<crate::models::Label>, String> {
    let result = async {
        let account = state.ensure_account().await?;
        let labels = state.provider.list_labels().await?;
        state.cache.upsert_labels(&account.email, &labels)?;
        Ok(labels)
    }
    .await;
    command(result)
}

#[tauri::command]
pub async fn list_messages(
    state: State<'_, AppState>,
    label_id: Option<String>,
    query: Option<String>,
    page_token: Option<String>,
) -> Result<MessagePage, String> {
    let label_filter = label_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let query_filter = query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let page_filter = page_token
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let result = async {
        let account = state.ensure_account().await?;
        match state
            .provider
            .list_messages(label_filter, query_filter, page_filter)
            .await
        {
            Ok(page) => {
                if let Some(label_id) = label_filter
                    && query_filter.is_none()
                    && page_filter.is_none()
                {
                    state
                        .cache
                        .replace_label_members(&account.email, label_id, &page.messages)?;
                } else {
                    state
                        .cache
                        .upsert_messages(&account.email, &page.messages)?;
                }
                Ok(MessagePage {
                    messages: page.messages,
                    next_page_token: page.next_page_token,
                    source: PageSource::Network,
                    warning: None,
                })
            }
            Err(error) => {
                let can_fallback = query_filter.is_none() && page_filter.is_none();
                if can_fallback {
                    let cached = state.cache.get_messages(&account.email, label_filter, 50)?;
                    if !cached.is_empty() {
                        return Ok(MessagePage {
                            messages: cached,
                            next_page_token: None,
                            source: PageSource::Cache,
                            warning: Some(format!("Не удалось обновить почту: {error}")),
                        });
                    }
                }
                Err(error)
            }
        }
    }
    .await;
    command(result)
}

#[tauri::command]
pub async fn get_message(
    state: State<'_, AppState>,
    message_id: String,
) -> Result<MessageDetail, String> {
    let result = async {
        let account = state.ensure_account().await?;
        // Opened messages are immutable; cached detail gives instant re-opens.
        if let Some(cached) = state
            .cache
            .get_message_detail(&account.email, &message_id)?
        {
            return Ok(cached);
        }
        let detail = state.provider.get_message(&message_id).await?;
        state
            .cache
            .upsert_messages(&account.email, std::slice::from_ref(&detail.summary))?;
        state.cache.upsert_message_detail(&account.email, &detail)?;
        Ok(detail)
    }
    .await;
    command(result)
}

#[tauri::command]
pub async fn send_message(
    state: State<'_, AppState>,
    input: SendMessageInput,
) -> Result<SendResult, String> {
    let result = async {
        let _ = state.ensure_account().await?;
        state.provider.send_message(&input).await
    }
    .await;
    command(result)
}

#[tauri::command]
pub async fn modify_message(
    state: State<'_, AppState>,
    message_id: String,
    add_label_ids: Option<Vec<String>>,
    remove_label_ids: Option<Vec<String>>,
) -> Result<crate::models::MessageSummary, String> {
    let add = add_label_ids.unwrap_or_default();
    let remove = remove_label_ids.unwrap_or_default();
    let result = async {
        let account = state.ensure_account().await?;
        let updated = state
            .provider
            .modify_message(&message_id, &add, &remove)
            .await?;
        state
            .cache
            .upsert_messages(&account.email, std::slice::from_ref(&updated))?;
        Ok(updated)
    }
    .await;
    command(result)
}

#[tauri::command]
pub async fn trash_message(state: State<'_, AppState>, message_id: String) -> Result<(), String> {
    let result = async {
        let account = state.ensure_account().await?;
        state.provider.trash_message(&message_id).await?;
        state.cache.delete_message(&account.email, &message_id)?;
        Ok(())
    }
    .await;
    command(result)
}

#[tauri::command]
pub async fn save_attachment(
    state: State<'_, AppState>,
    message_id: String,
    attachment_id: String,
    filename: String,
) -> Result<SavedAttachment, String> {
    let result = async {
        let bytes = state
            .provider
            .get_attachment(&message_id, &attachment_id)
            .await?;
        save_to_downloads(&filename, &bytes)
    }
    .await;
    command(result)
}

#[tauri::command]
pub async fn sync_now(state: State<'_, AppState>) -> Result<SyncResult, String> {
    let result = async {
        if !state.tokens.is_signed_in()? {
            return Err(AppError::AuthRequired);
        }
        sync::sync_new_mail(&state).await
    }
    .await;
    command(result)
}

fn save_to_downloads(filename: &str, bytes: &[u8]) -> AppResult<SavedAttachment> {
    let dir = dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join("Downloads")))
        .ok_or_else(|| AppError::File("не удалось определить папку «Загрузки»".into()))?;
    std::fs::create_dir_all(&dir)
        .map_err(|error| AppError::File(format!("не удалось создать папку загрузок: {error}")))?;
    let base_name = sanitize_filename(filename);
    let path = unique_path(&dir, &base_name);
    std::fs::write(&path, bytes)
        .map_err(|error| AppError::File(format!("не удалось сохранить файл: {error}")))?;
    let final_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&base_name)
        .to_string();
    Ok(SavedAttachment {
        path: path.to_string_lossy().into_owned(),
        filename: final_name,
    })
}

pub(crate) fn sanitize_filename(input: &str) -> String {
    let leaf = Path::new(input)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("attachment");
    let mut cleaned: String = leaf
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            {
                '_'
            } else {
                ch
            }
        })
        .collect();
    cleaned = cleaned
        .trim()
        .trim_end_matches(['.', ' '])
        .trim()
        .to_string();
    if cleaned.is_empty() {
        cleaned = "attachment".into();
    }
    if cleaned.chars().count() > 180 {
        cleaned = cleaned.chars().take(180).collect();
    }
    if is_reserved_windows_name(&cleaned) {
        cleaned.insert(0, '_');
    }
    cleaned
}

fn is_reserved_windows_name(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim()
        .to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.as_bytes()[3].is_ascii_digit())
}

fn unique_path(dir: &Path, filename: &str) -> PathBuf {
    let base = Path::new(filename);
    let stem = base
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("attachment");
    let extension = base
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| format!(".{value}"))
        .unwrap_or_default();
    for index in 1..10_000u32 {
        let candidate_name = if index == 1 {
            filename.to_string()
        } else {
            format!("{stem} ({index}){extension}")
        };
        let candidate = dir.join(candidate_name);
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{}_{}{}", stem, Uuid::new_v4().simple(), extension))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_traversal_and_invalid_characters() {
        assert_eq!(sanitize_filename("../../evil.txt"), "evil.txt");
        assert_eq!(
            sanitize_filename("a<b>c:d\"e|f?g*h.txt"),
            "a_b_c_d_e_f_g_h.txt"
        );
        assert_eq!(sanitize_filename("  ...  "), "attachment");
        assert_eq!(sanitize_filename("CON.txt"), "_CON.txt");
        assert_eq!(sanitize_filename("nul"), "_nul");
        assert_eq!(sanitize_filename("normal file.pdf"), "normal file.pdf");
    }

    #[test]
    fn unique_path_adds_counter_without_overwriting() {
        let dir =
            std::env::temp_dir().join(format!("mail-launcher-test-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = unique_path(&dir, "report.pdf");
        assert_eq!(first.file_name().unwrap(), "report.pdf");
        std::fs::write(&first, b"one").unwrap();
        let second = unique_path(&dir, "report.pdf");
        assert_eq!(second.file_name().unwrap(), "report (2).pdf");
        std::fs::write(&second, b"two").unwrap();
        let third = unique_path(&dir, "report.pdf");
        assert_eq!(third.file_name().unwrap(), "report (3).pdf");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

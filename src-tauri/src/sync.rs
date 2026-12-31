use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::error::{AppError, AppResult};
use crate::models::{MessageSummary, SyncResult};
use crate::state::AppState;

/// Polling cadence for Gmail `history.list`. Polling avoids needing a backend
/// or Google Cloud Pub/Sub in v1; notifications only arrive while the app runs.
pub const POLL_INTERVAL: Duration = Duration::from_secs(15);

pub async fn sync_new_mail(state: &AppState) -> AppResult<SyncResult> {
    let _guard = state.sync_lock.lock().await;
    let account = state.ensure_account().await?;

    if account.history_id.is_empty() {
        let fresh = state.provider.get_profile().await?;
        state.cache.upsert_account(&fresh)?;
        return Ok(SyncResult::default());
    }

    let batch = match state.provider.history_since(&account.history_id).await {
        Ok(batch) => batch,
        Err(AppError::HistoryExpired) => {
            // The cursor is too old for Gmail. Reset the baseline; the next
            // explicit refresh reloads the visible list without a toast storm.
            let fresh = state.provider.get_profile().await?;
            state.cache.upsert_account(&fresh)?;
            return Ok(SyncResult::default());
        }
        Err(error) => return Err(error),
    };

    let mut new_messages = Vec::new();
    for message_id in &batch.new_message_ids {
        if state
            .cache
            .get_message_summary(&account.email, message_id)?
            .is_some()
        {
            continue;
        }
        match state.provider.get_summary(message_id).await {
            Ok(summary) => {
                if summary.label_ids.iter().any(|label| label == "INBOX") {
                    state
                        .cache
                        .upsert_messages(&account.email, std::slice::from_ref(&summary))?;
                    new_messages.push(summary);
                }
            }
            Err(error) => {
                eprintln!("[sync] не удалось загрузить новое письмо {message_id}: {error}");
            }
        }
    }

    state
        .cache
        .update_history_id(&account.email, &batch.history_id)?;
    new_messages.sort_by_key(|message| std::cmp::Reverse(message.internal_date));
    Ok(SyncResult { new_messages })
}

pub async fn poll_loop(app: AppHandle) {
    let mut interval = tokio::time::interval(POLL_INTERVAL);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    interval.tick().await;

    loop {
        interval.tick().await;
        let state = app.state::<AppState>();
        match state.tokens.is_signed_in() {
            Ok(true) => {}
            Ok(false) => continue,
            Err(error) => {
                eprintln!("[sync] не удалось проверить вход: {error}");
                continue;
            }
        }
        match sync_new_mail(&state).await {
            Ok(result) if !result.new_messages.is_empty() => {
                notify_new_mail(&app, &result.new_messages);
                if let Err(error) = app.emit("mail://changed", &result) {
                    eprintln!("[sync] не удалось отправить событие интерфейсу: {error}");
                }
            }
            Ok(_) => {}
            Err(error) if error.is_auth_error() => {
                // Session expired; keep quiet. Commands will surface AuthRequired
                // and the UI will offer to sign in again.
            }
            Err(error) => eprintln!("[sync] {error}"),
        }
    }
}

pub fn notify_new_mail(app: &AppHandle, messages: &[MessageSummary]) {
    if messages.is_empty() {
        return;
    }
    let (title, body) = if messages.len() == 1 {
        let message = &messages[0];
        let sender = display_sender(&message.from);
        let subject = message.subject.trim();
        let subject = if subject.is_empty() {
            "(без темы)"
        } else {
            subject
        };
        (sender, subject.to_string())
    } else {
        (
            "Mail Launcher".to_string(),
            format!("Новых писем: {}", messages.len()),
        )
    };
    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        eprintln!("[notify] не удалось показать уведомление: {error}");
    }
}

fn display_sender(from: &str) -> String {
    let trimmed = from.trim();
    if trimmed.is_empty() {
        return "Новое письмо".into();
    }
    if let Some(start) = trimmed.rfind('<') {
        let name = trimmed[..start].trim().trim_matches('"').trim();
        if !name.is_empty() {
            return truncate_chars(name, 80);
        }
    }
    truncate_chars(trimmed.trim_matches(['<', '>']), 80)
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        value.to_string()
    } else {
        let mut truncated: String = value.chars().take(max_chars.saturating_sub(1)).collect();
        truncated.push('…');
        truncated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sender_display_prefers_name() {
        assert_eq!(display_sender("Алиса <alice@example.com>"), "Алиса");
        assert_eq!(display_sender("<bob@example.com>"), "bob@example.com");
        assert_eq!(display_sender("  "), "Новое письмо");
    }

    #[test]
    fn long_sender_is_truncated() {
        let long = format!("{} <x@example.com>", "Очень длинное имя ".repeat(10));
        let shown = display_sender(&long);
        assert!(shown.chars().count() <= 80);
        assert!(shown.ends_with('…'));
    }
}

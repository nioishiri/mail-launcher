use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use url::Url;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

pub const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const GMAIL_MODIFY_SCOPE: &str = "https://www.googleapis.com/auth/gmail.modify";

const CLIENT_ID_ENV: &str = "MAIL_LAUNCHER_GOOGLE_CLIENT_ID";
const CLIENT_SECRET_ENV: &str = "MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET";
const KEYRING_SERVICE: &str = "mail-launcher";
const KEYRING_USER: &str = "google-oauth";
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone)]
pub struct OAuthConfig {
    pub client_id: String,
    /// Google issues a client secret even for Desktop OAuth clients. Installed
    /// apps cannot keep it confidential (Google documents this), but Google's
    /// token endpoint still requires it on code exchange and refresh.
    pub client_secret: String,
    pub scope: String,
}

impl OAuthConfig {
    pub fn from_env() -> AppResult<Self> {
        let client_id = env_or_baked(CLIENT_ID_ENV, option_env!("MAIL_LAUNCHER_GOOGLE_CLIENT_ID"))
            .ok_or_else(|| {
                AppError::OAuth(format!(
                    "не задан {CLIENT_ID_ENV}. Скопируйте .env.example в .env и укажите Client ID Desktop OAuth-клиента из Google Cloud"
                ))
            })?;
        let client_secret =
            env_or_baked(CLIENT_SECRET_ENV, option_env!("MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET"))
                .ok_or_else(|| {
                    AppError::OAuth(format!(
                        "не задан {CLIENT_SECRET_ENV}. Укажите Client secret того же Desktop OAuth-клиента из Google Cloud (он обязателен для обмена кода на токены)"
                    ))
                })?;
        Ok(Self {
            client_id,
            client_secret,
            scope: GMAIL_MODIFY_SCOPE.to_string(),
        })
    }
}

fn env_or_baked(name: &str, baked: Option<&str>) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            baked
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TokenSet {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    #[serde(default)]
    pub scope: Option<String>,
}

pub trait TokenStore: Send + Sync {
    fn load(&self) -> AppResult<Option<TokenSet>>;
    fn save(&self, tokens: &TokenSet) -> AppResult<()>;
    fn clear(&self) -> AppResult<()>;
}

/// Stores the token bundle as a generic Windows Credential Manager entry.
pub struct CredentialManagerStore;

impl CredentialManagerStore {
    fn entry() -> AppResult<keyring::Entry> {
        keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
            .map_err(|error| AppError::Keyring(error.to_string()))
    }
}

impl TokenStore for CredentialManagerStore {
    fn load(&self) -> AppResult<Option<TokenSet>> {
        let entry = Self::entry()?;
        match entry.get_password() {
            Ok(raw) => {
                let tokens = serde_json::from_str(&raw).map_err(|_| {
                    AppError::Keyring(
                        "сохранённые данные входа повреждены; удалите запись mail-launcher в Credential Manager".into(),
                    )
                })?;
                Ok(Some(tokens))
            }
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(AppError::Keyring(error.to_string())),
        }
    }

    fn save(&self, tokens: &TokenSet) -> AppResult<()> {
        let raw =
            serde_json::to_string(tokens).map_err(|error| AppError::Keyring(error.to_string()))?;
        Self::entry()?
            .set_password(&raw)
            .map_err(|error| AppError::Keyring(error.to_string()))
    }

    fn clear(&self) -> AppResult<()> {
        match Self::entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(AppError::Keyring(error.to_string())),
        }
    }
}

#[cfg(test)]
pub struct MemoryTokenStore {
    tokens: std::sync::Mutex<Option<TokenSet>>,
}

#[cfg(test)]
impl MemoryTokenStore {
    pub fn new() -> Self {
        Self {
            tokens: std::sync::Mutex::new(None),
        }
    }
}

#[cfg(test)]
impl TokenStore for MemoryTokenStore {
    fn load(&self) -> AppResult<Option<TokenSet>> {
        Ok(self.tokens.lock().unwrap().clone())
    }

    fn save(&self, tokens: &TokenSet) -> AppResult<()> {
        *self.tokens.lock().unwrap() = Some(tokens.clone());
        Ok(())
    }

    fn clear(&self) -> AppResult<()> {
        *self.tokens.lock().unwrap() = None;
        Ok(())
    }
}

pub struct TokenManager {
    store: Arc<dyn TokenStore>,
    http: reqwest::Client,
    refresh_lock: tokio::sync::Mutex<()>,
    /// Avoids hitting Credential Manager for every Gmail request in a list sync.
    cached: std::sync::Mutex<Option<TokenSet>>,
}

impl TokenManager {
    pub fn new(store: Arc<dyn TokenStore>, http: reqwest::Client) -> Self {
        Self {
            store,
            http,
            refresh_lock: tokio::sync::Mutex::new(()),
            cached: std::sync::Mutex::new(None),
        }
    }

    fn set_cache(&self, tokens: Option<TokenSet>) {
        if let Ok(mut cached) = self.cached.lock() {
            *cached = tokens;
        }
    }

    fn cached_tokens(&self) -> Option<TokenSet> {
        self.cached.lock().ok().and_then(|cached| cached.clone())
    }

    pub fn is_signed_in(&self) -> AppResult<bool> {
        if self.cached_tokens().is_some() {
            return Ok(true);
        }
        let tokens = self.store.load()?;
        if tokens.is_some() {
            self.set_cache(tokens.clone());
        }
        Ok(tokens.is_some())
    }

    pub fn save_tokens(&self, tokens: &TokenSet) -> AppResult<()> {
        self.store.save(tokens)?;
        self.set_cache(Some(tokens.clone()));
        Ok(())
    }

    pub fn clear_tokens(&self) -> AppResult<()> {
        self.store.clear()?;
        self.set_cache(None);
        Ok(())
    }

    pub async fn access_token(&self, force_refresh: bool) -> AppResult<String> {
        let _guard = self.refresh_lock.lock().await;
        let tokens = match self.cached_tokens() {
            Some(tokens) => tokens,
            None => {
                let Some(tokens) = self.store.load()? else {
                    return Err(AppError::AuthRequired);
                };
                self.set_cache(Some(tokens.clone()));
                tokens
            }
        };
        if !force_refresh && tokens.expires_at - 60 > now_secs() {
            return Ok(tokens.access_token);
        }
        let config = OAuthConfig::from_env()?;
        let refreshed = refresh_tokens(&self.http, &config, &tokens).await?;
        self.store.save(&refreshed)?;
        self.set_cache(Some(refreshed.clone()));
        Ok(refreshed.access_token)
    }
}

pub fn pkce_pair() -> (String, String) {
    let verifier = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    (verifier, challenge)
}

pub fn generate_state() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

pub fn build_auth_url(
    config: &OAuthConfig,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
) -> AppResult<String> {
    let mut url = Url::parse(GOOGLE_AUTH_URL)
        .map_err(|error| AppError::OAuth(format!("некорректный auth URL: {error}")))?;
    url.query_pairs_mut()
        .append_pair("client_id", &config.client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", &config.scope)
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent")
        .append_pair("state", state)
        .append_pair("code_challenge", code_challenge)
        .append_pair("code_challenge_method", "S256");
    Ok(url.into())
}

pub async fn perform_login(app: &AppHandle, http: &reqwest::Client) -> AppResult<TokenSet> {
    let config = OAuthConfig::from_env()?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.map_err(|error| {
        AppError::OAuth(format!("не удалось запустить loopback-сервер: {error}"))
    })?;
    let port = listener
        .local_addr()
        .map_err(|error| {
            AppError::OAuth(format!(
                "не удалось определить порт loopback-сервера: {error}"
            ))
        })?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{port}");
    let (verifier, challenge) = pkce_pair();
    let state = generate_state();
    let auth_url = build_auth_url(&config, &redirect_uri, &state, &challenge)?;

    app.opener()
        .open_url(auth_url, None::<&str>)
        .map_err(|error| {
            AppError::OAuth(format!("не удалось открыть системный браузер: {error}"))
        })?;

    let code = wait_for_callback(listener, &state, CALLBACK_TIMEOUT).await?;
    exchange_code(http, &config, &code, &verifier, &redirect_uri).await
}

async fn wait_for_callback(
    listener: TcpListener,
    expected_state: &str,
    timeout: Duration,
) -> AppResult<String> {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return Err(timeout_error());
        }
        let (mut stream, _) = match tokio::time::timeout(remaining, listener.accept()).await {
            Ok(Ok(connection)) => connection,
            Ok(Err(error)) => {
                return Err(AppError::OAuth(format!(
                    "loopback-сервер не смог принять ответ браузера: {error}"
                )));
            }
            Err(_) => return Err(timeout_error()),
        };

        let Some(target) = read_request_target(&mut stream).await else {
            let _ = respond(
                &mut stream,
                "400 Bad Request",
                &page("Некорректный запрос."),
            )
            .await;
            continue;
        };
        let url = Url::parse(&target).or_else(|_| Url::parse(&format!("http://127.0.0.1{target}")));
        let Ok(url) = url else {
            let _ = respond(&mut stream, "400 Bad Request", &page("Некорректный адрес.")).await;
            continue;
        };
        let params: HashMap<String, String> = url.query_pairs().into_owned().collect();

        if let Some(error) = params.get("error") {
            let _ = respond(
                &mut stream,
                "200 OK",
                &page("Вход отменён или отклонён. Вернитесь в Mail Launcher."),
            )
            .await;
            return Err(AppError::OAuth(format!(
                "Google отклонил вход: {error}. Попробуйте войти снова."
            )));
        }

        let Some(code) = params.get("code").cloned() else {
            let _ = respond(
                &mut stream,
                "404 Not Found",
                &page("Ожидание ответа Google…"),
            )
            .await;
            continue;
        };
        if params.get("state").map(String::as_str) != Some(expected_state) {
            let _ = respond(
                &mut stream,
                "400 Bad Request",
                &page("Проверка state не пройдена. Вернитесь в приложение и попробуйте снова."),
            )
            .await;
            continue;
        }

        let _ = respond(
            &mut stream,
            "200 OK",
            &page("Вход выполнен. Это окно можно закрыть и вернуться в Mail Launcher."),
        )
        .await;
        return Ok(code);
    }
}

fn timeout_error() -> AppError {
    AppError::OAuth("время ожидания входа истекло (5 минут). Попробуйте снова.".into())
}

async fn read_request_target(stream: &mut TcpStream) -> Option<String> {
    let mut buffer = vec![0u8; 8192];
    let mut total = 0;
    loop {
        if total >= buffer.len() {
            break;
        }
        match tokio::time::timeout(Duration::from_secs(2), stream.read(&mut buffer[total..])).await
        {
            Ok(Ok(0)) | Err(_) => break,
            Ok(Ok(read)) => {
                total += read;
                if buffer[..total]
                    .windows(4)
                    .any(|window| window == b"\r\n\r\n")
                {
                    break;
                }
            }
            Ok(Err(_)) => break,
        }
    }
    let request = String::from_utf8_lossy(&buffer[..total]);
    let first_line = request.lines().next()?;
    let mut parts = first_line.split_whitespace();
    let method = parts.next()?;
    if method != "GET" {
        return None;
    }
    parts.next().map(str::to_string)
}

async fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.flush().await;
}

fn page(message: &str) -> String {
    format!(
        "<!doctype html><html lang=\"ru\"><head><meta charset=\"utf-8\"><title>Mail Launcher</title><style>body{{font-family:'Segoe UI',sans-serif;background:#f4f6fb;color:#1f2937;display:flex;min-height:100vh;align-items:center;justify-content:center;margin:0}}main{{background:#fff;padding:40px 48px;border-radius:18px;box-shadow:0 18px 50px rgba(15,23,42,.12);max-width:480px;text-align:center}}h1{{font-size:20px;margin:0 0 12px}}p{{margin:0;line-height:1.5;color:#4b5563}}</style></head><body><main><h1>Mail Launcher</h1><p>{message}</p></main></body></html>"
    )
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    scope: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

async fn post_token(http: &reqwest::Client, form: &[(&str, &str)]) -> AppResult<TokenResponse> {
    let response = http
        .post(GOOGLE_TOKEN_URL)
        .form(form)
        .send()
        .await
        .map_err(|error| AppError::Network(error.to_string()))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| AppError::Network(error.to_string()))?;
    let parsed: TokenResponse = serde_json::from_str(&body).map_err(|_| {
        AppError::OAuth(format!(
            "неожиданный ответ токен-эндпоинта Google (HTTP {})",
            status.as_u16()
        ))
    })?;
    if !status.is_success() {
        let code = parsed
            .error
            .unwrap_or_else(|| format!("http_{}", status.as_u16()));
        if code == "invalid_grant" {
            return Err(AppError::AuthRequired);
        }
        let description = parsed
            .error_description
            .filter(|value| !value.is_empty())
            .map(|value| format!(": {value}"))
            .unwrap_or_default();
        return Err(AppError::OAuth(format!("{code}{description}")));
    }
    Ok(parsed)
}

async fn exchange_code(
    http: &reqwest::Client,
    config: &OAuthConfig,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
) -> AppResult<TokenSet> {
    let response = post_token(
        http,
        &[
            ("client_id", config.client_id.as_str()),
            ("client_secret", config.client_secret.as_str()),
            ("code", code),
            ("code_verifier", verifier),
            ("redirect_uri", redirect_uri),
            ("grant_type", "authorization_code"),
        ],
    )
    .await?;
    let access_token = response
        .access_token
        .ok_or_else(|| AppError::OAuth("Google не вернул access token".into()))?;
    let refresh_token = response.refresh_token.ok_or_else(|| {
        AppError::OAuth(
            "Google не вернул refresh token. Отзовите доступ приложения в настройках Google-аккаунта и войдите снова.".into(),
        )
    })?;
    Ok(TokenSet {
        access_token,
        refresh_token,
        expires_at: now_secs() + response.expires_in.unwrap_or(3600),
        scope: response.scope.or_else(|| Some(config.scope.clone())),
    })
}

async fn refresh_tokens(
    http: &reqwest::Client,
    config: &OAuthConfig,
    current: &TokenSet,
) -> AppResult<TokenSet> {
    let response = post_token(
        http,
        &[
            ("client_id", config.client_id.as_str()),
            ("client_secret", config.client_secret.as_str()),
            ("refresh_token", current.refresh_token.as_str()),
            ("grant_type", "refresh_token"),
        ],
    )
    .await?;
    let access_token = response
        .access_token
        .ok_or_else(|| AppError::OAuth("Google не вернул обновлённый access token".into()))?;
    Ok(TokenSet {
        access_token,
        refresh_token: response
            .refresh_token
            .unwrap_or_else(|| current.refresh_token.clone()),
        expires_at: now_secs() + response.expires_in.unwrap_or(3600),
        scope: response.scope.or_else(|| current.scope.clone()),
    })
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_pair_is_valid_s256() {
        let (verifier, challenge) = pkce_pair();
        assert!((43..=128).contains(&verifier.len()));
        assert!(verifier.chars().all(|ch| ch.is_ascii_alphanumeric()));
        let expected = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        assert_eq!(challenge, expected);
        assert!(!challenge.contains('='));
    }

    #[test]
    fn state_is_random_looking_and_long_enough() {
        let a = generate_state();
        let b = generate_state();
        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
    }

    #[test]
    fn auth_url_has_only_gmail_modify_and_pkce_params() {
        let config = OAuthConfig {
            client_id: "client.apps.googleusercontent.com".into(),
            client_secret: "test-only-secret".into(),
            scope: GMAIL_MODIFY_SCOPE.into(),
        };
        let auth_url = build_auth_url(
            &config,
            "http://127.0.0.1:4242",
            "state-value",
            "challenge-value",
        )
        .unwrap();
        assert!(!auth_url.contains("test-only-secret"));
        let url = Url::parse(&auth_url).unwrap();
        let params: HashMap<String, String> = url.query_pairs().into_owned().collect();
        assert_eq!(
            params.get("response_type").map(String::as_str),
            Some("code")
        );
        assert_eq!(
            params.get("scope").map(String::as_str),
            Some(GMAIL_MODIFY_SCOPE)
        );
        assert_eq!(
            params.get("access_type").map(String::as_str),
            Some("offline")
        );
        assert_eq!(
            params.get("code_challenge_method").map(String::as_str),
            Some("S256")
        );
        assert_eq!(
            params.get("redirect_uri").map(String::as_str),
            Some("http://127.0.0.1:4242")
        );
        assert!(!params.contains_key("client_secret"));
        assert_eq!(
            params.get("client_id").map(String::as_str),
            Some(config.client_id.as_str())
        );
    }

    #[tokio::test]
    async fn token_manager_reuses_unexpired_access_token() {
        let store = Arc::new(MemoryTokenStore::new());
        store
            .save(&TokenSet {
                access_token: "access-123".into(),
                refresh_token: "refresh-123".into(),
                expires_at: now_secs() + 3600,
                scope: Some(GMAIL_MODIFY_SCOPE.into()),
            })
            .unwrap();
        let manager = TokenManager::new(store, reqwest::Client::new());
        assert!(manager.is_signed_in().unwrap());
        assert_eq!(manager.access_token(false).await.unwrap(), "access-123");
    }

    #[tokio::test]
    async fn missing_tokens_require_login() {
        let manager = TokenManager::new(Arc::new(MemoryTokenStore::new()), reqwest::Client::new());
        assert!(!manager.is_signed_in().unwrap());
        let error = manager.access_token(false).await.unwrap_err();
        assert!(error.is_auth_error());
    }

    async fn send_callback_request(listener_addr: std::net::SocketAddr, target: &str) -> String {
        let mut client = TcpStream::connect(listener_addr).await.unwrap();
        let request = format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
        client.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        client.read_to_end(&mut response).await.unwrap();
        String::from_utf8_lossy(&response).into_owned()
    }

    #[tokio::test]
    async fn loopback_callback_accepts_matching_state() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let addr = listener.local_addr().unwrap();
        let wait = tokio::spawn(wait_for_callback(
            listener,
            "expected-state",
            Duration::from_secs(3),
        ));
        let response =
            send_callback_request(addr, "/?code=auth-code-123&state=expected-state").await;
        assert!(response.contains("200 OK"));
        assert!(response.contains("Вход выполнен"));
        let code = wait.await.unwrap().unwrap();
        assert_eq!(code, "auth-code-123");
    }

    #[tokio::test]
    async fn loopback_callback_ignores_wrong_state_then_accepts_real_one() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let addr = listener.local_addr().unwrap();
        let wait = tokio::spawn(wait_for_callback(
            listener,
            "expected-state",
            Duration::from_secs(3),
        ));
        let wrong = send_callback_request(addr, "/?code=evil&state=wrong").await;
        assert!(wrong.contains("400 Bad Request"));
        let right = send_callback_request(addr, "/?code=good&state=expected-state").await;
        assert!(right.contains("200 OK"));
        assert_eq!(wait.await.unwrap().unwrap(), "good");
    }

    #[tokio::test]
    async fn loopback_callback_reports_denied_consent() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let addr = listener.local_addr().unwrap();
        let wait = tokio::spawn(wait_for_callback(
            listener,
            "expected-state",
            Duration::from_secs(3),
        ));
        let response =
            send_callback_request(addr, "/?error=access_denied&state=expected-state").await;
        assert!(response.contains("200 OK"));
        let error = wait.await.unwrap().unwrap_err();
        assert!(error.to_string().contains("access_denied"));
    }

    #[tokio::test]
    async fn loopback_callback_times_out() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let error = wait_for_callback(listener, "state", Duration::from_millis(80))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("время ожидания"));
    }
}

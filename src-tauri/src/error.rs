use std::fmt;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Нет подключения к интернету или сервер недоступен: {0}")]
    Network(String),
    #[error("Gmail API вернул ошибку {status}: {message}")]
    GmailApi { status: u16, message: String },
    #[error("Требуется вход в Google-аккаунт")]
    AuthRequired,
    #[error("Ошибка авторизации: {0}")]
    OAuth(String),
    #[error("Ошибка хранилища учётных данных: {0}")]
    Keyring(String),
    #[error("Ошибка локального кэша: {0}")]
    Database(String),
    #[error("Некорректные данные: {0}")]
    Validation(String),
    #[error("Ошибка файла: {0}")]
    File(String),
    #[error("История изменений Gmail устарела, требуется повторная синхронизация")]
    HistoryExpired,
    #[error("{0}")]
    Other(String),
}

impl AppError {
    pub fn is_auth_error(&self) -> bool {
        matches!(self, Self::AuthRequired)
    }
}

pub type AppResult<T> = Result<T, AppError>;

pub fn to_command_error(error: impl fmt::Display) -> String {
    error.to_string()
}

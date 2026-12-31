use std::sync::Arc;

use crate::auth::TokenManager;
use crate::cache::Cache;
use crate::error::AppResult;
use crate::models::AccountProfile;
use crate::provider::MailProvider;

pub struct AppState {
    pub cache: Arc<Cache>,
    pub tokens: Arc<TokenManager>,
    pub provider: Arc<dyn MailProvider>,
    pub http: reqwest::Client,
    pub login_lock: tokio::sync::Mutex<()>,
    pub sync_lock: tokio::sync::Mutex<()>,
}

impl AppState {
    /// v1 has one account, but all cache rows and provider calls are keyed by
    /// account id so multiple accounts can be added without a schema rewrite.
    pub async fn ensure_account(&self) -> AppResult<AccountProfile> {
        if let Some(account) = self.cache.get_primary_account()? {
            return Ok(account);
        }
        let profile = self.provider.get_profile().await?;
        self.cache.upsert_account(&profile)?;
        Ok(profile)
    }
}

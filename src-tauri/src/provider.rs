use async_trait::async_trait;

use crate::error::AppResult;
use crate::models::{
    AccountProfile, Label, MessageDetail, MessageSummary, SendMessageInput, SendResult,
};

#[derive(Debug, Clone)]
pub struct ProviderPage {
    pub messages: Vec<MessageSummary>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Clone)]
pub struct HistoryBatch {
    pub history_id: String,
    pub new_message_ids: Vec<String>,
}

/// Boundary between provider-agnostic app logic and a concrete mail backend.
/// Gmail implements it today; JMAP can implement it later without leaking
/// provider-specific types into commands, cache, sync, or the UI.
#[async_trait]
pub trait MailProvider: Send + Sync {
    async fn get_profile(&self) -> AppResult<AccountProfile>;
    async fn list_labels(&self) -> AppResult<Vec<Label>>;
    async fn list_messages(
        &self,
        label_id: Option<&str>,
        query: Option<&str>,
        page_token: Option<&str>,
    ) -> AppResult<ProviderPage>;
    async fn get_summary(&self, message_id: &str) -> AppResult<MessageSummary>;
    async fn get_message(&self, message_id: &str) -> AppResult<MessageDetail>;
    async fn send_message(&self, input: &SendMessageInput) -> AppResult<SendResult>;
    async fn modify_message(
        &self,
        message_id: &str,
        add_label_ids: &[String],
        remove_label_ids: &[String],
    ) -> AppResult<MessageSummary>;
    async fn trash_message(&self, message_id: &str) -> AppResult<()>;
    async fn get_attachment(&self, message_id: &str, attachment_id: &str) -> AppResult<Vec<u8>>;
    async fn history_since(&self, start_history_id: &str) -> AppResult<HistoryBatch>;
}

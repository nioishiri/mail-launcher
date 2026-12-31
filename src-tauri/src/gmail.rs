use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use futures_util::{StreamExt, stream};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use url::Url;

use crate::auth::TokenManager;
use crate::error::{AppError, AppResult};
use crate::header::{decode_rfc2047, unescape_html};
use crate::mime;
use crate::models::{
    AccountProfile, AttachmentMeta, Label, LabelType, MessageDetail, MessageSummary,
    SendMessageInput, SendResult,
};
use crate::provider::{HistoryBatch, MailProvider, ProviderPage};

const GMAIL_BASE: &str = "https://gmail.googleapis.com/gmail/v1/users/me";
const LIST_PAGE_SIZE: usize = 30;
const METADATA_HEADERS: [&str; 4] = ["From", "To", "Subject", "Date"];
const MAX_HISTORY_PAGES: usize = 20;

#[derive(Clone)]
pub struct GmailProvider {
    http: reqwest::Client,
    tokens: Arc<TokenManager>,
}

impl GmailProvider {
    pub fn new(http: reqwest::Client, tokens: Arc<TokenManager>) -> Self {
        Self { http, tokens }
    }

    async fn request_json(
        &self,
        method: Method,
        url: &str,
        body: Option<&Value>,
    ) -> AppResult<Value> {
        for attempt in 0..2 {
            let token = self.tokens.access_token(attempt > 0).await?;
            let mut request = self.http.request(method.clone(), url).bearer_auth(token);
            if let Some(body) = body {
                request = request.json(body);
            }
            let response = request
                .send()
                .await
                .map_err(|error| AppError::Network(error.to_string()))?;
            let status = response.status();
            let text = response
                .text()
                .await
                .map_err(|error| AppError::Network(error.to_string()))?;
            if status == StatusCode::UNAUTHORIZED {
                if attempt == 0 {
                    continue;
                }
                return Err(AppError::AuthRequired);
            }
            if !status.is_success() {
                return Err(gmail_error(status.as_u16(), &text));
            }
            if text.trim().is_empty() {
                return Ok(Value::Null);
            }
            return serde_json::from_str(&text).map_err(|error| AppError::GmailApi {
                status: status.as_u16(),
                message: format!("некорректный JSON в ответе Gmail API: {error}"),
            });
        }
        Err(AppError::AuthRequired)
    }

    fn message_url(&self, suffix: &str) -> String {
        format!("{GMAIL_BASE}/{suffix}")
    }
}

#[async_trait]
impl MailProvider for GmailProvider {
    async fn get_profile(&self) -> AppResult<AccountProfile> {
        let value = self
            .request_json(Method::GET, &self.message_url("profile"), None)
            .await?;
        Ok(AccountProfile {
            email: string_field(&value, "emailAddress")?,
            messages_total: u64_field(&value, "messagesTotal"),
            threads_total: u64_field(&value, "threadsTotal"),
            history_id: value_to_string(value.get("historyId")).unwrap_or_default(),
        })
    }

    async fn list_labels(&self) -> AppResult<Vec<Label>> {
        let value = self
            .request_json(Method::GET, &self.message_url("labels"), None)
            .await?;
        let mut labels = Vec::new();
        if let Some(items) = value.get("labels").and_then(Value::as_array) {
            for item in items {
                let Some(id) = item.get("id").and_then(Value::as_str) else {
                    continue;
                };
                let kind = match item.get("type").and_then(Value::as_str) {
                    Some("system") => LabelType::System,
                    _ => LabelType::User,
                };
                labels.push(Label {
                    id: id.to_string(),
                    name: item
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or(id)
                        .to_string(),
                    kind,
                    messages_total: u64_field(item, "messagesTotal"),
                    messages_unread: u64_field(item, "messagesUnread"),
                });
            }
        }
        Ok(labels)
    }

    async fn list_messages(
        &self,
        label_id: Option<&str>,
        query: Option<&str>,
        page_token: Option<&str>,
    ) -> AppResult<ProviderPage> {
        let mut url = Url::parse(&self.message_url("messages"))
            .map_err(|error| AppError::Other(error.to_string()))?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("maxResults", &LIST_PAGE_SIZE.to_string());
            if let Some(label_id) = label_id.filter(|value| !value.is_empty()) {
                pairs.append_pair("labelIds", label_id);
            }
            if let Some(query) = query.filter(|value| !value.trim().is_empty()) {
                pairs.append_pair("q", query.trim());
            }
            if let Some(page_token) = page_token.filter(|value| !value.is_empty()) {
                pairs.append_pair("pageToken", page_token);
            }
        }
        let value = self.request_json(Method::GET, url.as_str(), None).await?;
        let ids: Vec<String> = value
            .get("messages")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.get("id").and_then(Value::as_str).map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let next_page_token = value
            .get("nextPageToken")
            .and_then(Value::as_str)
            .map(str::to_string);

        let fetched = stream::iter(
            ids.into_iter()
                .map(|id| async move { self.get_summary(&id).await }),
        )
        .buffered(8)
        .collect::<Vec<AppResult<MessageSummary>>>()
        .await;
        let mut messages = Vec::with_capacity(fetched.len());
        for result in fetched {
            messages.push(result?);
        }
        Ok(ProviderPage {
            messages,
            next_page_token,
        })
    }

    async fn get_summary(&self, message_id: &str) -> AppResult<MessageSummary> {
        let mut url = Url::parse(&self.message_url(&format!("messages/{message_id}")))
            .map_err(|error| AppError::Other(error.to_string()))?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("format", "metadata");
            for header in METADATA_HEADERS {
                pairs.append_pair("metadataHeaders", header);
            }
        }
        let value = self.request_json(Method::GET, url.as_str(), None).await?;
        parse_summary(&value)
    }

    async fn get_message(&self, message_id: &str) -> AppResult<MessageDetail> {
        let mut url = Url::parse(&self.message_url(&format!("messages/{message_id}")))
            .map_err(|error| AppError::Other(error.to_string()))?;
        url.query_pairs_mut().append_pair("format", "full");
        let value = self.request_json(Method::GET, url.as_str(), None).await?;
        parse_detail(&value)
    }

    async fn send_message(&self, input: &SendMessageInput) -> AppResult<SendResult> {
        let profile = self.get_profile().await?;
        let raw = mime::build_raw_message(&profile.email, input)?;
        let mut body = serde_json::Map::new();
        body.insert("raw".into(), Value::String(raw));
        if let Some(thread_id) = input.thread_id.as_deref().filter(|value| !value.is_empty()) {
            body.insert("threadId".into(), Value::String(thread_id.to_string()));
        }
        let value = self
            .request_json(
                Method::POST,
                &self.message_url("messages/send"),
                Some(&Value::Object(body)),
            )
            .await?;
        Ok(SendResult {
            id: string_field(&value, "id")?,
            thread_id: value
                .get("threadId")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        })
    }

    async fn modify_message(
        &self,
        message_id: &str,
        add_label_ids: &[String],
        remove_label_ids: &[String],
    ) -> AppResult<MessageSummary> {
        let body = json!({
            "addLabelIds": add_label_ids,
            "removeLabelIds": remove_label_ids,
        });
        self.request_json(
            Method::POST,
            &self.message_url(&format!("messages/{message_id}/modify")),
            Some(&body),
        )
        .await?;
        self.get_summary(message_id).await
    }

    async fn trash_message(&self, message_id: &str) -> AppResult<()> {
        self.request_json(
            Method::POST,
            &self.message_url(&format!("messages/{message_id}/trash")),
            None,
        )
        .await?;
        Ok(())
    }

    async fn get_attachment(&self, message_id: &str, attachment_id: &str) -> AppResult<Vec<u8>> {
        let value = self
            .request_json(
                Method::GET,
                &self.message_url(&format!(
                    "messages/{message_id}/attachments/{attachment_id}"
                )),
                None,
            )
            .await?;
        let data = value
            .get("data")
            .and_then(Value::as_str)
            .ok_or_else(|| AppError::GmailApi {
                status: 500,
                message: "Gmail не вернул данные вложения".into(),
            })?;
        decode_b64url_bytes(data).ok_or_else(|| AppError::GmailApi {
            status: 500,
            message: "не удалось декодировать вложение".into(),
        })
    }

    async fn history_since(&self, start_history_id: &str) -> AppResult<HistoryBatch> {
        let mut page_token: Option<String> = None;
        let mut latest_history_id: Option<String> = None;
        let mut ids = Vec::new();
        let mut seen = HashSet::new();

        for _ in 0..MAX_HISTORY_PAGES {
            let mut url = Url::parse(&self.message_url("history"))
                .map_err(|error| AppError::Other(error.to_string()))?;
            {
                let mut pairs = url.query_pairs_mut();
                pairs.append_pair("startHistoryId", start_history_id);
                pairs.append_pair("labelId", "INBOX");
                pairs.append_pair("historyTypes", "messageAdded");
                if let Some(token) = &page_token {
                    pairs.append_pair("pageToken", token);
                }
            }
            let value = match self.request_json(Method::GET, url.as_str(), None).await {
                Ok(value) => value,
                Err(AppError::GmailApi { status: 404, .. }) => {
                    return Err(AppError::HistoryExpired);
                }
                Err(error) => return Err(error),
            };
            let (history_id, page_ids, next_token) = collect_history_page(&value);
            if let Some(history_id) = history_id {
                latest_history_id = Some(history_id);
            }
            for id in page_ids {
                if seen.insert(id.clone()) {
                    ids.push(id);
                }
            }
            page_token = next_token;
            if page_token.is_none() {
                break;
            }
        }

        let history_id = latest_history_id.ok_or_else(|| AppError::GmailApi {
            status: 500,
            message: "Gmail не вернул historyId".into(),
        })?;
        Ok(HistoryBatch {
            history_id,
            new_message_ids: ids,
        })
    }
}

fn collect_history_page(value: &Value) -> (Option<String>, Vec<String>, Option<String>) {
    let history_id = value_to_string(value.get("historyId"));
    let mut ids = Vec::new();
    if let Some(history) = value.get("history").and_then(Value::as_array) {
        for entry in history {
            if let Some(added) = entry.get("messagesAdded").and_then(Value::as_array) {
                for item in added {
                    if let Some(id) = item.pointer("/message/id").and_then(Value::as_str) {
                        ids.push(id.to_string());
                    }
                }
            }
        }
    }
    let next = value
        .get("nextPageToken")
        .and_then(Value::as_str)
        .map(str::to_string);
    (history_id, ids, next)
}

fn parse_summary(value: &Value) -> AppResult<MessageSummary> {
    let id = string_field(value, "id")?;
    let thread_id = value
        .get("threadId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let label_ids = value
        .get("labelIds")
        .and_then(Value::as_array)
        .map(|labels| {
            labels
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let internal_date = value
        .get("internalDate")
        .map(|raw| {
            raw.as_str()
                .and_then(|text| text.parse::<i64>().ok())
                .or_else(|| raw.as_i64())
                .unwrap_or(0)
        })
        .unwrap_or(0);
    let headers = value.pointer("/payload/headers").and_then(Value::as_array);
    let has_attachments = value
        .get("payload")
        .map(payload_has_attachment)
        .unwrap_or(false);
    let mut summary = MessageSummary {
        id,
        thread_id,
        from: header_value(headers, "From"),
        to: header_value(headers, "To"),
        subject: header_value(headers, "Subject"),
        snippet: unescape_html(
            value
                .get("snippet")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        ),
        date: header_value(headers, "Date"),
        internal_date,
        label_ids,
        is_unread: false,
        is_starred: false,
        has_attachments,
    };
    summary.refresh_flags();
    Ok(summary)
}

#[derive(Default)]
struct ExtractedBody {
    text: Option<String>,
    html: Option<String>,
    attachments: Vec<AttachmentMeta>,
}

fn parse_detail(value: &Value) -> AppResult<MessageDetail> {
    let summary = parse_summary(value)?;
    let headers = value.pointer("/payload/headers").and_then(Value::as_array);
    let mut extracted = ExtractedBody::default();
    if let Some(payload) = value.get("payload") {
        extract_parts(payload, &mut extracted);
    }
    let body_html = extracted.html.filter(|html| !html.trim().is_empty());
    let mut summary = summary;
    if !extracted.attachments.is_empty() {
        summary.has_attachments = true;
    }
    Ok(MessageDetail {
        summary,
        cc: header_value(headers, "Cc"),
        bcc: header_value(headers, "Bcc"),
        message_id_header: header_value(headers, "Message-ID"),
        references: header_value(headers, "References"),
        body_text: extracted.text.unwrap_or_default(),
        body_html,
        attachments: extracted.attachments,
    })
}

fn extract_parts(part: &Value, out: &mut ExtractedBody) {
    let mime_type = part
        .get("mimeType")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_ascii_lowercase();
    let filename = decode_rfc2047(
        part.get("filename")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    );
    let body = part.get("body");

    if !filename.is_empty() {
        if let Some(attachment_id) = body
            .and_then(|body| body.get("attachmentId"))
            .and_then(Value::as_str)
        {
            out.attachments.push(AttachmentMeta {
                id: attachment_id.to_string(),
                filename: filename.clone(),
                mime_type: mime_type.clone(),
                size: body
                    .and_then(|body| body.get("size"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0),
            });
        }
    } else if let Some(data) = body
        .and_then(|body| body.get("data"))
        .and_then(Value::as_str)
    {
        if mime_type == "text/plain" && out.text.is_none() {
            out.text =
                decode_b64url_bytes(data).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        } else if mime_type == "text/html" && out.html.is_none() {
            out.html =
                decode_b64url_bytes(data).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        }
    }

    if let Some(parts) = part.get("parts").and_then(Value::as_array) {
        for child in parts {
            extract_parts(child, out);
        }
    }
}

fn payload_has_attachment(part: &Value) -> bool {
    if let Some(filename) = part.get("filename").and_then(Value::as_str)
        && !filename.is_empty()
    {
        return true;
    }
    part.get("parts")
        .and_then(Value::as_array)
        .map(|parts| parts.iter().any(payload_has_attachment))
        .unwrap_or(false)
}

fn header_value(headers: Option<&Vec<Value>>, name: &str) -> String {
    headers
        .and_then(|headers| {
            headers.iter().find(|header| {
                header
                    .get("name")
                    .and_then(Value::as_str)
                    .map(|header_name| header_name.eq_ignore_ascii_case(name))
                    .unwrap_or(false)
            })
        })
        .and_then(|header| header.get("value"))
        .and_then(Value::as_str)
        .map(decode_rfc2047)
        .unwrap_or_default()
}

fn decode_b64url_bytes(data: &str) -> Option<Vec<u8>> {
    let trimmed = data.trim_end_matches('=');
    URL_SAFE_NO_PAD.decode(trimmed).ok()
}

fn string_field(value: &Value, field: &str) -> AppResult<String> {
    value
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| AppError::GmailApi {
            status: 500,
            message: format!("в ответе Gmail отсутствует поле «{field}»"),
        })
}

fn u64_field(value: &Value, field: &str) -> u64 {
    value
        .get(field)
        .and_then(|raw| {
            raw.as_u64()
                .or_else(|| raw.as_str().and_then(|text| text.parse::<u64>().ok()))
        })
        .unwrap_or(0)
}

fn value_to_string(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

fn gmail_error(status: u16, body: &str) -> AppError {
    let message = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            value
                .pointer("/error/message")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .filter(|message| !message.trim().is_empty())
        .unwrap_or_else(|| format!("HTTP {status}"));
    AppError::GmailApi { status, message }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64(text: &str) -> String {
        URL_SAFE_NO_PAD.encode(text.as_bytes())
    }

    fn metadata_message() -> Value {
        json!({
            "id": "msg-1",
            "threadId": "thread-1",
            "labelIds": ["INBOX", "UNREAD", "STARRED"],
            "snippet": "Краткий текст письма",
            "internalDate": "1767225600000",
            "payload": {
                "mimeType": "multipart/mixed",
                "filename": "",
                "headers": [
                    {"name": "From", "value": "Алиса <alice@example.com>"},
                    {"name": "To", "value": "me@example.com"},
                    {"name": "Subject", "value": "Привет"},
                    {"name": "Date", "value": "Thu, 1 Jan 2026 10:00:00 +0000"}
                ],
                "parts": [
                    {"partId": "0", "mimeType": "text/plain", "filename": "", "body": {"size": 5}},
                    {"partId": "1", "mimeType": "application/pdf", "filename": "doc.pdf", "body": {"size": 100}}
                ]
            }
        })
    }

    #[test]
    fn decodes_rfc2047_headers_and_html_snippet() {
        let subject = format!(
            "=?UTF-8?B?{}?=",
            base64::engine::general_purpose::STANDARD.encode("Привет из Gmail")
        );
        let value = json!({
            "id": "msg-encoded",
            "threadId": "thread-encoded",
            "labelIds": ["INBOX"],
            "snippet": "It&#39;s &quot;encoded&quot; &amp; fine",
            "internalDate": "1767225600000",
            "payload": {
                "headers": [
                    {
                        "name": "From",
                        "value": format!(
                            "=?UTF-8?B?{}?= <alice@example.com>",
                            base64::engine::general_purpose::STANDARD.encode("Алиса")
                        )
                    },
                    {"name": "Subject", "value": subject},
                    {"name": "Date", "value": "Thu, 1 Jan 2026 10:00:00 +0000"}
                ]
            }
        });
        let summary = parse_summary(&value).unwrap();
        assert_eq!(summary.from, "Алиса <alice@example.com>");
        assert_eq!(summary.subject, "Привет из Gmail");
        assert_eq!(summary.snippet, "It's \"encoded\" & fine");
    }

    #[test]
    fn parses_metadata_summary() {
        let summary = parse_summary(&metadata_message()).unwrap();
        assert_eq!(summary.id, "msg-1");
        assert_eq!(summary.thread_id, "thread-1");
        assert_eq!(summary.from, "Алиса <alice@example.com>");
        assert_eq!(summary.subject, "Привет");
        assert_eq!(summary.internal_date, 1767225600000);
        assert!(summary.is_unread);
        assert!(summary.is_starred);
        assert!(summary.has_attachments);
        assert_eq!(summary.label_ids, vec!["INBOX", "UNREAD", "STARRED"]);
    }

    #[test]
    fn parses_html_and_plain_and_attachments() {
        let value = json!({
            "id": "msg-2",
            "threadId": "thread-2",
            "labelIds": ["INBOX"],
            "snippet": "snippet",
            "internalDate": "1767225600000",
            "payload": {
                "mimeType": "multipart/mixed",
                "headers": [
                    {"name": "From", "value": "alice@example.com"},
                    {"name": "To", "value": "me@example.com"},
                    {"name": "Cc", "value": "carol@example.com"},
                    {"name": "Subject", "value": "HTML"},
                    {"name": "Date", "value": "Thu, 1 Jan 2026 10:00:00 +0000"},
                    {"name": "Message-ID", "value": "<msg-2@mail.gmail.com>"},
                    {"name": "References", "value": "<root@mail.gmail.com>"}
                ],
                "parts": [
                    {
                        "mimeType": "multipart/alternative",
                        "parts": [
                            {"mimeType": "text/plain", "filename": "", "body": {"data": b64("Plain body")}},
                            {"mimeType": "text/html", "filename": "", "body": {"data": b64("<p>HTML body</p>")}}
                        ]
                    },
                    {
                        "mimeType": "application/pdf",
                        "filename": "report.pdf",
                        "body": {"attachmentId": "att-1", "size": 2048}
                    }
                ]
            }
        });
        let detail = parse_detail(&value).unwrap();
        assert_eq!(detail.body_text, "Plain body");
        assert_eq!(detail.body_html.as_deref(), Some("<p>HTML body</p>"));
        assert_eq!(detail.cc, "carol@example.com");
        assert_eq!(detail.message_id_header, "<msg-2@mail.gmail.com>");
        assert_eq!(detail.references, "<root@mail.gmail.com>");
        assert_eq!(detail.attachments.len(), 1);
        assert_eq!(detail.attachments[0].id, "att-1");
        assert_eq!(detail.attachments[0].filename, "report.pdf");
        assert_eq!(detail.attachments[0].mime_type, "application/pdf");
        assert_eq!(detail.attachments[0].size, 2048);
        assert!(detail.summary.has_attachments);
    }

    #[test]
    fn plain_single_part_message_is_parsed() {
        let value = json!({
            "id": "msg-3",
            "threadId": "thread-3",
            "labelIds": ["INBOX"],
            "snippet": "snippet",
            "internalDate": "1767225600000",
            "payload": {
                "mimeType": "text/plain",
                "filename": "",
                "headers": [
                    {"name": "From", "value": "bob@example.com"},
                    {"name": "To", "value": "me@example.com"},
                    {"name": "Subject", "value": "Plain"}
                ],
                "body": {"data": b64("Single part body")}
            }
        });
        let detail = parse_detail(&value).unwrap();
        assert_eq!(detail.body_text, "Single part body");
        assert!(detail.body_html.is_none());
        assert!(!detail.summary.has_attachments);
    }

    #[test]
    fn missing_id_is_an_error() {
        let error = parse_summary(&json!({"threadId": "t"})).unwrap_err();
        assert!(error.to_string().contains("id"));
    }

    #[test]
    fn collects_history_pages() {
        let value = json!({
            "historyId": "999",
            "nextPageToken": "next",
            "history": [
                {"messagesAdded": [{"message": {"id": "a", "threadId": "ta", "labelIds": ["INBOX"]}}]},
                {"messagesAdded": [{"message": {"id": "b", "threadId": "tb", "labelIds": ["INBOX"]}}]}
            ]
        });
        let (history_id, ids, next) = collect_history_page(&value);
        assert_eq!(history_id.as_deref(), Some("999"));
        assert_eq!(ids, vec!["a", "b"]);
        assert_eq!(next.as_deref(), Some("next"));
    }

    #[test]
    fn history_without_changes_still_returns_history_id() {
        let (history_id, ids, next) = collect_history_page(&json!({"historyId": "1000"}));
        assert_eq!(history_id.as_deref(), Some("1000"));
        assert!(ids.is_empty());
        assert!(next.is_none());
    }

    #[test]
    fn gmail_error_extracts_message() {
        let error = gmail_error(
            403,
            r#"{"error":{"code":403,"message":"Insufficient Permission"}}"#,
        );
        match error {
            AppError::GmailApi { status, message } => {
                assert_eq!(status, 403);
                assert_eq!(message, "Insufficient Permission");
            }
            other => panic!("unexpected error: {other}"),
        }
    }
}

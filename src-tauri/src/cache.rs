use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::error::{AppError, AppResult};
use crate::models::{
    AccountProfile, AttachmentMeta, Label, LabelType, MessageDetail, MessageSummary,
};

const MESSAGE_COLUMNS: &str = "m.id, m.thread_id, m.from_addr, m.to_addrs, m.subject, m.snippet, m.date_header, m.internal_date, m.label_ids, m.has_attachments";

pub struct Cache {
    conn: Mutex<Connection>,
}

impl Cache {
    pub fn open(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                AppError::Database(format!("не удалось создать каталог кэша: {error}"))
            })?;
        }
        let conn = Connection::open(path).map_err(db_error)?;
        let cache = Self {
            conn: Mutex::new(conn),
        };
        cache.init()?;
        Ok(cache)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory().map_err(db_error)?;
        let cache = Self {
            conn: Mutex::new(conn),
        };
        cache.init()?;
        Ok(cache)
    }

    fn conn(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| AppError::Database("блокировка базы данных повреждена".into()))
    }

    fn init(&self) -> AppResult<()> {
        let conn = self.conn()?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                email TEXT NOT NULL,
                messages_total INTEGER NOT NULL DEFAULT 0,
                threads_total INTEGER NOT NULL DEFAULT 0,
                history_id TEXT NOT NULL DEFAULT '',
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS labels (
                account_id TEXT NOT NULL,
                id TEXT NOT NULL,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                messages_total INTEGER NOT NULL DEFAULT 0,
                messages_unread INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (account_id, id)
            );

            CREATE TABLE IF NOT EXISTS messages (
                account_id TEXT NOT NULL,
                id TEXT NOT NULL,
                thread_id TEXT NOT NULL,
                from_addr TEXT NOT NULL,
                to_addrs TEXT NOT NULL,
                subject TEXT NOT NULL,
                snippet TEXT NOT NULL,
                date_header TEXT NOT NULL,
                internal_date INTEGER NOT NULL,
                label_ids TEXT NOT NULL,
                has_attachments INTEGER NOT NULL DEFAULT 0,
                cached_at INTEGER NOT NULL,
                PRIMARY KEY (account_id, id)
            );

            CREATE INDEX IF NOT EXISTS idx_messages_account_date
                ON messages (account_id, internal_date DESC);

            CREATE TABLE IF NOT EXISTS message_labels (
                account_id TEXT NOT NULL,
                message_id TEXT NOT NULL,
                label_id TEXT NOT NULL,
                PRIMARY KEY (account_id, message_id, label_id)
            );

            CREATE INDEX IF NOT EXISTS idx_message_labels_lookup
                ON message_labels (account_id, label_id, message_id);

            CREATE TABLE IF NOT EXISTS message_details (
                account_id TEXT NOT NULL,
                id TEXT NOT NULL,
                cc TEXT NOT NULL,
                bcc TEXT NOT NULL,
                message_id_header TEXT NOT NULL,
                references_header TEXT NOT NULL,
                body_text TEXT NOT NULL,
                body_html TEXT,
                attachments TEXT NOT NULL,
                cached_at INTEGER NOT NULL,
                PRIMARY KEY (account_id, id)
            );
            ",
        )
        .map_err(db_error)
    }

    pub fn upsert_account(&self, profile: &AccountProfile) -> AppResult<()> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO accounts (id, email, messages_total, threads_total, history_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
                email = excluded.email,
                messages_total = excluded.messages_total,
                threads_total = excluded.threads_total,
                history_id = excluded.history_id,
                updated_at = excluded.updated_at",
            params![
                profile.email,
                profile.email,
                profile.messages_total as i64,
                profile.threads_total as i64,
                profile.history_id,
                now_secs(),
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn get_primary_account(&self) -> AppResult<Option<AccountProfile>> {
        let conn = self.conn()?;
        conn.query_row(
            "SELECT email, messages_total, threads_total, history_id
             FROM accounts
             ORDER BY updated_at DESC
             LIMIT 1",
            [],
            |row| {
                Ok(AccountProfile {
                    email: row.get(0)?,
                    messages_total: row.get::<_, i64>(1)? as u64,
                    threads_total: row.get::<_, i64>(2)? as u64,
                    history_id: row.get(3)?,
                })
            },
        )
        .optional()
        .map_err(db_error)
    }

    pub fn update_history_id(&self, account_id: &str, history_id: &str) -> AppResult<()> {
        let conn = self.conn()?;
        conn.execute(
            "UPDATE accounts SET history_id = ?1, updated_at = ?2 WHERE id = ?3",
            params![history_id, now_secs(), account_id],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn upsert_labels(&self, account_id: &str, labels: &[Label]) -> AppResult<()> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(db_error)?;
        tx.execute(
            "DELETE FROM labels WHERE account_id = ?1",
            params![account_id],
        )
        .map_err(db_error)?;
        {
            let mut statement = tx
                .prepare(
                    "INSERT INTO labels (account_id, id, name, kind, messages_total, messages_unread)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                )
                .map_err(db_error)?;
            for label in labels {
                statement
                    .execute(params![
                        account_id,
                        label.id,
                        label.name,
                        label.kind.as_str(),
                        label.messages_total as i64,
                        label.messages_unread as i64
                    ])
                    .map_err(db_error)?;
            }
        }
        tx.commit().map_err(db_error)
    }

    pub fn get_labels(&self, account_id: &str) -> AppResult<Vec<Label>> {
        let conn = self.conn()?;
        let mut statement = conn
            .prepare(
                "SELECT id, name, kind, messages_total, messages_unread
                 FROM labels WHERE account_id = ?1",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(params![account_id], |row| {
                Ok(Label {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind: LabelType::from_db(&row.get::<_, String>(2)?),
                    messages_total: row.get::<_, i64>(3)? as u64,
                    messages_unread: row.get::<_, i64>(4)? as u64,
                })
            })
            .map_err(db_error)?;
        let mut labels = Vec::new();
        for label in rows {
            labels.push(label.map_err(db_error)?);
        }
        labels.sort_by(|a, b| {
            label_priority(&a.id)
                .cmp(&label_priority(&b.id))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(labels)
    }

    pub fn upsert_messages(&self, account_id: &str, messages: &[MessageSummary]) -> AppResult<()> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(db_error)?;
        for message in messages {
            write_message(&tx, account_id, message)?;
        }
        tx.commit().map_err(db_error)
    }

    /// Refresh the first page of a label: messages no longer returned for that
    /// label stop appearing in cached lists, while their details stay reusable.
    pub fn replace_label_members(
        &self,
        account_id: &str,
        label_id: &str,
        messages: &[MessageSummary],
    ) -> AppResult<()> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(db_error)?;
        tx.execute(
            "DELETE FROM message_labels WHERE account_id = ?1 AND label_id = ?2",
            params![account_id, label_id],
        )
        .map_err(db_error)?;
        for message in messages {
            write_message(&tx, account_id, message)?;
        }
        tx.commit().map_err(db_error)
    }

    pub fn get_message_summary(
        &self,
        account_id: &str,
        message_id: &str,
    ) -> AppResult<Option<MessageSummary>> {
        let conn = self.conn()?;
        let sql = format!(
            "SELECT {MESSAGE_COLUMNS} FROM messages m WHERE m.account_id = ?1 AND m.id = ?2"
        );
        conn.query_row(&sql, params![account_id, message_id], map_message_row)
            .optional()
            .map_err(db_error)
    }

    pub fn get_messages(
        &self,
        account_id: &str,
        label_id: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<MessageSummary>> {
        let conn = self.conn()?;
        let limit = limit as i64;
        let mut messages = Vec::new();
        if let Some(label_id) = label_id {
            let sql = format!(
                "SELECT {MESSAGE_COLUMNS}
                 FROM messages m
                 JOIN message_labels ml
                   ON ml.account_id = m.account_id AND ml.message_id = m.id
                 WHERE m.account_id = ?1 AND ml.label_id = ?2
                 ORDER BY m.internal_date DESC
                 LIMIT ?3"
            );
            let mut statement = conn.prepare(&sql).map_err(db_error)?;
            let rows = statement
                .query_map(params![account_id, label_id, limit], map_message_row)
                .map_err(db_error)?;
            for row in rows {
                messages.push(row.map_err(db_error)?);
            }
        } else {
            let sql = format!(
                "SELECT {MESSAGE_COLUMNS}
                 FROM messages m
                 WHERE m.account_id = ?1
                 ORDER BY m.internal_date DESC
                 LIMIT ?2"
            );
            let mut statement = conn.prepare(&sql).map_err(db_error)?;
            let rows = statement
                .query_map(params![account_id, limit], map_message_row)
                .map_err(db_error)?;
            for row in rows {
                messages.push(row.map_err(db_error)?);
            }
        }
        Ok(messages)
    }

    pub fn upsert_message_detail(&self, account_id: &str, detail: &MessageDetail) -> AppResult<()> {
        let attachments = serde_json::to_string(&detail.attachments)
            .map_err(|error| AppError::Database(error.to_string()))?;
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO message_details
                (account_id, id, cc, bcc, message_id_header, references_header, body_text, body_html, attachments, cached_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(account_id, id) DO UPDATE SET
                cc = excluded.cc,
                bcc = excluded.bcc,
                message_id_header = excluded.message_id_header,
                references_header = excluded.references_header,
                body_text = excluded.body_text,
                body_html = excluded.body_html,
                attachments = excluded.attachments,
                cached_at = excluded.cached_at",
            params![
                account_id,
                detail.summary.id,
                detail.cc,
                detail.bcc,
                detail.message_id_header,
                detail.references,
                detail.body_text,
                detail.body_html,
                attachments,
                now_secs(),
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn get_message_detail(
        &self,
        account_id: &str,
        message_id: &str,
    ) -> AppResult<Option<MessageDetail>> {
        let (cc, bcc, message_id_header, references, body_text, body_html, attachments_json) = {
            let conn = self.conn()?;
            let detail = conn
                .query_row(
                    "SELECT cc, bcc, message_id_header, references_header, body_text, body_html, attachments
                     FROM message_details WHERE account_id = ?1 AND id = ?2",
                    params![account_id, message_id],
                    |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                            row.get::<_, String>(3)?,
                            row.get::<_, String>(4)?,
                            row.get::<_, Option<String>>(5)?,
                            row.get::<_, String>(6)?,
                        ))
                    },
                )
                .optional()
                .map_err(db_error)?;
            match detail {
                Some(detail) => detail,
                None => return Ok(None),
            }
        };
        let Some(summary) = self.get_message_summary(account_id, message_id)? else {
            return Ok(None);
        };
        let attachments: Vec<AttachmentMeta> = serde_json::from_str(&attachments_json)
            .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(Some(MessageDetail {
            summary,
            cc,
            bcc,
            message_id_header,
            references,
            body_text,
            body_html,
            attachments,
        }))
    }

    pub fn delete_message(&self, account_id: &str, message_id: &str) -> AppResult<()> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(db_error)?;
        tx.execute(
            "DELETE FROM message_labels WHERE account_id = ?1 AND message_id = ?2",
            params![account_id, message_id],
        )
        .map_err(db_error)?;
        tx.execute(
            "DELETE FROM messages WHERE account_id = ?1 AND id = ?2",
            params![account_id, message_id],
        )
        .map_err(db_error)?;
        tx.execute(
            "DELETE FROM message_details WHERE account_id = ?1 AND id = ?2",
            params![account_id, message_id],
        )
        .map_err(db_error)?;
        tx.commit().map_err(db_error)
    }

    pub fn clear_all(&self) -> AppResult<()> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(db_error)?;
        for table in [
            "message_details",
            "message_labels",
            "messages",
            "labels",
            "accounts",
        ] {
            tx.execute(&format!("DELETE FROM {table}"), [])
                .map_err(db_error)?;
        }
        tx.commit().map_err(db_error)
    }
}

fn write_message(
    tx: &Transaction<'_>,
    account_id: &str,
    message: &MessageSummary,
) -> AppResult<()> {
    let label_ids_json = serde_json::to_string(&message.label_ids)
        .map_err(|error| AppError::Database(error.to_string()))?;
    tx.execute(
        "INSERT INTO messages
            (account_id, id, thread_id, from_addr, to_addrs, subject, snippet, date_header, internal_date, label_ids, has_attachments, cached_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(account_id, id) DO UPDATE SET
            thread_id = excluded.thread_id,
            from_addr = excluded.from_addr,
            to_addrs = excluded.to_addrs,
            subject = excluded.subject,
            snippet = excluded.snippet,
            date_header = excluded.date_header,
            internal_date = excluded.internal_date,
            label_ids = excluded.label_ids,
            has_attachments = excluded.has_attachments,
            cached_at = excluded.cached_at",
        params![
            account_id,
            message.id,
            message.thread_id,
            message.from,
            message.to,
            message.subject,
            message.snippet,
            message.date,
            message.internal_date,
            label_ids_json,
            message.has_attachments as i64,
            now_secs(),
        ],
    )
    .map_err(db_error)?;

    tx.execute(
        "DELETE FROM message_labels WHERE account_id = ?1 AND message_id = ?2",
        params![account_id, message.id],
    )
    .map_err(db_error)?;
    {
        let mut statement = tx
            .prepare(
                "INSERT OR IGNORE INTO message_labels (account_id, message_id, label_id)
                 VALUES (?1, ?2, ?3)",
            )
            .map_err(db_error)?;
        for label_id in &message.label_ids {
            statement
                .execute(params![account_id, message.id, label_id])
                .map_err(db_error)?;
        }
    }
    Ok(())
}

fn map_message_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MessageSummary> {
    let label_ids_json: String = row.get(8)?;
    let label_ids: Vec<String> = serde_json::from_str(&label_ids_json).unwrap_or_default();
    let mut summary = MessageSummary {
        id: row.get(0)?,
        thread_id: row.get(1)?,
        from: row.get(2)?,
        to: row.get(3)?,
        subject: row.get(4)?,
        snippet: row.get(5)?,
        date: row.get(6)?,
        internal_date: row.get(7)?,
        label_ids,
        is_unread: false,
        is_starred: false,
        has_attachments: row.get::<_, i64>(9)? != 0,
    };
    summary.refresh_flags();
    Ok(summary)
}

fn label_priority(label_id: &str) -> u32 {
    match label_id {
        "INBOX" => 0,
        "STARRED" => 1,
        "SENT" => 2,
        "DRAFT" => 3,
        "SPAM" => 4,
        "TRASH" => 5,
        _ => 100,
    }
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

fn db_error(error: rusqlite::Error) -> AppError {
    AppError::Database(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PageSource;

    fn summary(id: &str, labels: &[&str], date: i64) -> MessageSummary {
        MessageSummary {
            id: id.into(),
            thread_id: format!("thread-{id}"),
            from: "Alice <alice@example.com>".into(),
            to: "me@example.com".into(),
            subject: format!("Subject {id}"),
            snippet: "Snippet".into(),
            date: "Mon, 1 Jan 2026 10:00:00 +0000".into(),
            internal_date: date,
            label_ids: labels.iter().map(|label| label.to_string()).collect(),
            is_unread: labels.contains(&"UNREAD"),
            is_starred: labels.contains(&"STARRED"),
            has_attachments: false,
        }
    }

    fn profile() -> AccountProfile {
        AccountProfile {
            email: "me@example.com".into(),
            messages_total: 42,
            threads_total: 20,
            history_id: "100".into(),
        }
    }

    #[test]
    fn account_roundtrip() {
        let cache = Cache::open_in_memory().unwrap();
        assert!(cache.get_primary_account().unwrap().is_none());
        cache.upsert_account(&profile()).unwrap();
        let account = cache.get_primary_account().unwrap().unwrap();
        assert_eq!(account, profile());
        cache.update_history_id(&account.email, "200").unwrap();
        assert_eq!(
            cache.get_primary_account().unwrap().unwrap().history_id,
            "200"
        );
    }

    #[test]
    fn labels_are_cached_and_ordered() {
        let cache = Cache::open_in_memory().unwrap();
        let labels = vec![
            Label {
                id: "Label_2".into(),
                name: "Работа".into(),
                kind: LabelType::User,
                messages_total: 3,
                messages_unread: 1,
            },
            Label {
                id: "INBOX".into(),
                name: "INBOX".into(),
                kind: LabelType::System,
                messages_total: 10,
                messages_unread: 2,
            },
            Label {
                id: "SENT".into(),
                name: "SENT".into(),
                kind: LabelType::System,
                messages_total: 5,
                messages_unread: 0,
            },
        ];
        cache.upsert_labels("me@example.com", &labels).unwrap();
        let cached = cache.get_labels("me@example.com").unwrap();
        assert_eq!(
            cached
                .iter()
                .map(|label| label.id.as_str())
                .collect::<Vec<_>>(),
            vec!["INBOX", "SENT", "Label_2"]
        );
        // Replacing labels removes stale ones.
        cache.upsert_labels("me@example.com", &labels[..1]).unwrap();
        assert_eq!(cache.get_labels("me@example.com").unwrap().len(), 1);
    }

    #[test]
    fn messages_filter_by_label_and_order_by_date() {
        let cache = Cache::open_in_memory().unwrap();
        let account = "me@example.com";
        let first = summary("m1", &["INBOX", "UNREAD"], 1000);
        let second = summary("m2", &["INBOX"], 2000);
        let third = summary("m3", &["SENT"], 3000);
        cache
            .upsert_messages(account, &[first.clone(), second.clone(), third.clone()])
            .unwrap();

        let inbox = cache.get_messages(account, Some("INBOX"), 10).unwrap();
        assert_eq!(
            inbox
                .iter()
                .map(|message| message.id.as_str())
                .collect::<Vec<_>>(),
            vec!["m2", "m1"]
        );
        assert!(!inbox[0].is_unread);
        assert!(inbox[1].is_unread);

        let sent = cache.get_messages(account, Some("SENT"), 10).unwrap();
        assert_eq!(sent.len(), 1);
        let all = cache.get_messages(account, None, 10).unwrap();
        assert_eq!(
            all.iter()
                .map(|message| message.id.as_str())
                .collect::<Vec<_>>(),
            vec!["m3", "m2", "m1"]
        );

        // Updating labels replaces the old label rows.
        let mut updated = first.clone();
        updated.label_ids = vec!["INBOX".into(), "STARRED".into()];
        updated.refresh_flags();
        cache.upsert_messages(account, &[updated.clone()]).unwrap();
        let starred = cache.get_messages(account, Some("STARRED"), 10).unwrap();
        assert_eq!(starred.len(), 1);
        assert!(starred[0].is_starred);
        assert!(!starred[0].is_unread);
    }

    #[test]
    fn detail_is_cached_and_overlays_latest_summary() {
        let cache = Cache::open_in_memory().unwrap();
        let account = "me@example.com";
        let base = summary("m1", &["INBOX", "UNREAD"], 1000);
        let detail = MessageDetail {
            summary: base.clone(),
            cc: "cc@example.com".into(),
            bcc: String::new(),
            message_id_header: "<m1@example.com>".into(),
            references: String::new(),
            body_text: "Hello".into(),
            body_html: Some("<p>Hello</p>".into()),
            attachments: vec![AttachmentMeta {
                id: "att1".into(),
                filename: "file.txt".into(),
                mime_type: "text/plain".into(),
                size: 5,
            }],
        };
        cache
            .upsert_messages(account, std::slice::from_ref(&base))
            .unwrap();
        cache.upsert_message_detail(account, &detail).unwrap();

        let cached = cache.get_message_detail(account, "m1").unwrap().unwrap();
        assert_eq!(cached.body_text, "Hello");
        assert_eq!(cached.attachments.len(), 1);
        assert!(cached.summary.is_unread);

        let mut read = base;
        read.label_ids = vec!["INBOX".into()];
        read.refresh_flags();
        cache.upsert_messages(account, &[read]).unwrap();
        let cached = cache.get_message_detail(account, "m1").unwrap().unwrap();
        assert!(!cached.summary.is_unread);
    }

    #[test]
    fn delete_and_clear() {
        let cache = Cache::open_in_memory().unwrap();
        let account = "me@example.com";
        cache.upsert_account(&profile()).unwrap();
        cache
            .upsert_messages(account, &[summary("m1", &["INBOX"], 1000)])
            .unwrap();
        cache
            .upsert_labels(
                account,
                &[Label {
                    id: "INBOX".into(),
                    name: "INBOX".into(),
                    kind: LabelType::System,
                    messages_total: 1,
                    messages_unread: 0,
                }],
            )
            .unwrap();
        cache.delete_message(account, "m1").unwrap();
        assert!(cache.get_message_summary(account, "m1").unwrap().is_none());
        assert!(
            cache
                .get_messages(account, Some("INBOX"), 10)
                .unwrap()
                .is_empty()
        );

        cache.clear_all().unwrap();
        assert!(cache.get_primary_account().unwrap().is_none());
        assert!(cache.get_labels(account).unwrap().is_empty());
    }

    #[test]
    fn replacing_label_members_removes_stale_inbox_rows() {
        let cache = Cache::open_in_memory().unwrap();
        let account = "me@example.com";
        let first = summary("m1", &["INBOX", "UNREAD"], 1000);
        let second = summary("m2", &["INBOX"], 2000);
        cache
            .upsert_messages(account, &[first.clone(), second])
            .unwrap();
        // m2 was archived elsewhere and is no longer in the first INBOX page.
        cache
            .replace_label_members(account, "INBOX", std::slice::from_ref(&first))
            .unwrap();
        let inbox = cache.get_messages(account, Some("INBOX"), 10).unwrap();
        assert_eq!(
            inbox
                .iter()
                .map(|message| message.id.as_str())
                .collect::<Vec<_>>(),
            vec!["m1"]
        );
        // The old summary still exists for other labels/details, just not INBOX.
        assert!(cache.get_message_summary(account, "m2").unwrap().is_some());

        // An empty first page clears the inbox membership entirely.
        cache.replace_label_members(account, "INBOX", &[]).unwrap();
        assert!(
            cache
                .get_messages(account, Some("INBOX"), 10)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn page_source_serializes_lowercase() {
        let json = serde_json::to_string(&PageSource::Cache).unwrap();
        assert_eq!(json, "\"cache\"");
    }
}

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::{SendAttachmentInput, SendMessageInput};

/// Gmail's JSON `messages.send` request uses a simple upload. Base64url + JSON
/// expands the raw MIME by about a third, so cap the raw message at 3.5 MiB to
/// keep the HTTP request safely inside the ~5 MB simple-upload ceiling.
pub const MAX_SIMPLE_SEND_BYTES: usize = 3 * 1024 * 1024 + 512 * 1024;

pub fn build_raw_message(from: &str, input: &SendMessageInput) -> AppResult<String> {
    let from = clean_header(from);
    let to = clean_header(&input.to);
    let cc = clean_header(&input.cc);
    let bcc = clean_header(&input.bcc);
    if to.is_empty() && cc.is_empty() && bcc.is_empty() {
        return Err(AppError::Validation(
            "Укажите хотя бы одного получателя в поле «Кому», «Копия» или «Скрытая копия»".into(),
        ));
    }
    if from.is_empty() {
        return Err(AppError::Validation(
            "Не удалось определить адрес отправителя".into(),
        ));
    }

    let mut headers = vec![format!("From: {from}")];
    if !to.is_empty() {
        headers.push(format!("To: {to}"));
    }
    if !cc.is_empty() {
        headers.push(format!("Cc: {cc}"));
    }
    if !bcc.is_empty() {
        headers.push(format!("Bcc: {bcc}"));
    }
    headers.push(format!("Subject: {}", encode_header(&input.subject)));
    if let Some(in_reply_to) = input
        .in_reply_to
        .as_deref()
        .map(clean_header)
        .filter(|value| !value.is_empty())
    {
        headers.push(format!("In-Reply-To: {in_reply_to}"));
    }
    if let Some(references) = input
        .references
        .as_deref()
        .map(clean_header)
        .filter(|value| !value.is_empty())
    {
        headers.push(format!("References: {references}"));
    }
    headers.push("MIME-Version: 1.0".into());

    let raw_mime = if input.attachments.is_empty() {
        format!(
            "{}\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
            headers.join("\r\n"),
            wrap_base64(input.body.as_bytes())
        )
    } else {
        let boundary = format!(
            "=_MailLauncher_{}_{}",
            Uuid::new_v4().simple(),
            Uuid::new_v4().simple()
        );
        let mut parts = Vec::with_capacity(input.attachments.len() + 1);
        parts.push(format!(
            "--{boundary}\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
            wrap_base64(input.body.as_bytes())
        ));
        for attachment in &input.attachments {
            parts.push(build_attachment_part(&boundary, attachment)?);
        }
        format!(
            "{}\r\nContent-Type: multipart/mixed; boundary=\"{boundary}\"\r\n\r\n{}--{boundary}--\r\n",
            headers.join("\r\n"),
            parts.join("")
        )
    };

    if raw_mime.len() > MAX_SIMPLE_SEND_BYTES {
        return Err(AppError::Validation(
            "Письмо слишком большое для отправки (лимит около 3,5 МБ с учётом вложений). Уменьшите размер вложений.".into(),
        ));
    }

    Ok(URL_SAFE_NO_PAD.encode(raw_mime.as_bytes()))
}

fn build_attachment_part(boundary: &str, attachment: &SendAttachmentInput) -> AppResult<String> {
    let data = decode_base64(&attachment.data_base64).map_err(|error| {
        AppError::Validation(format!(
            "не удалось прочитать вложение «{}»: {error}",
            attachment.filename
        ))
    })?;
    let mime = sanitize_mime(&attachment.mime_type);
    let (name_param, disposition) = content_disposition(&attachment.filename);
    Ok(format!(
        "--{boundary}\r\nContent-Type: {mime}; name=\"{name_param}\"\r\nContent-Disposition: {disposition}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
        wrap_base64(&data)
    ))
}

pub fn decode_base64(data: &str) -> AppResult<Vec<u8>> {
    let compact: String = data.chars().filter(|ch| !ch.is_whitespace()).collect();
    if compact.is_empty() {
        return Ok(Vec::new());
    }
    STANDARD
        .decode(&compact)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(&compact))
        .or_else(|_| URL_SAFE_NO_PAD.decode(compact.trim_end_matches('=')))
        .map_err(|_| {
            AppError::Validation("файл повреждён или имеет неверную base64-кодировку".into())
        })
}

fn wrap_base64(bytes: &[u8]) -> String {
    let encoded = STANDARD.encode(bytes);
    encoded
        .as_bytes()
        .chunks(76)
        .map(|chunk| std::str::from_utf8(chunk).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\r\n")
}

fn encode_header(value: &str) -> String {
    let clean = clean_header(value);
    if clean.is_ascii() {
        return clean;
    }
    let mut words = Vec::new();
    let mut chunk = String::new();
    for ch in clean.chars() {
        if !chunk.is_empty() && chunk.len() + ch.len_utf8() > 36 {
            words.push(format!("=?UTF-8?B?{}?=", STANDARD.encode(chunk.as_bytes())));
            chunk.clear();
        }
        chunk.push(ch);
    }
    if !chunk.is_empty() {
        words.push(format!("=?UTF-8?B?{}?=", STANDARD.encode(chunk.as_bytes())));
    }
    words.join("\r\n ")
}

fn content_disposition(filename: &str) -> (String, String) {
    let clean = clean_header(filename);
    let clean = if clean.is_empty() {
        "attachment".to_string()
    } else {
        clean
    };
    let fallback = if clean.is_ascii() {
        let mapped: String = clean
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric()
                    || matches!(ch, ' ' | '.' | '_' | '-' | '(' | ')' | '+')
                {
                    ch
                } else {
                    '_'
                }
            })
            .collect();
        let trimmed = mapped.trim().trim_matches('.').trim().to_string();
        if trimmed.is_empty() {
            "attachment".to_string()
        } else {
            trimmed
        }
    } else {
        "attachment".to_string()
    };
    let encoded = percent_encode(&clean);
    (
        fallback.clone(),
        format!("attachment; filename=\"{fallback}\"; filename*=UTF-8''{encoded}"),
    )
}

fn percent_encode(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            output.push(*byte as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

fn clean_header(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if matches!(ch, '\r' | '\n' | '\t') {
                ' '
            } else {
                ch
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn sanitize_mime(value: &str) -> String {
    let base = value.split(';').next().unwrap_or_default().trim();
    if !base.is_empty()
        && base
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'.' | b'+'))
    {
        base.to_string()
    } else {
        "application/octet-stream".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> SendMessageInput {
        SendMessageInput {
            to: "bob@example.com".into(),
            cc: String::new(),
            bcc: String::new(),
            subject: "Hello".into(),
            body: "Привет, Боб!".into(),
            thread_id: None,
            in_reply_to: None,
            references: None,
            attachments: vec![],
        }
    }

    fn decode_raw(raw: &str) -> String {
        let bytes = URL_SAFE_NO_PAD.decode(raw).unwrap();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn plain_message_has_headers_and_decodable_body() {
        let raw = build_raw_message("me@example.com", &input()).unwrap();
        let mime = decode_raw(&raw);
        assert!(mime.starts_with("From: me@example.com\r\nTo: bob@example.com\r\n"));
        assert!(mime.contains("Subject: Hello\r\n"));
        assert!(mime.contains("Content-Type: text/plain; charset=UTF-8\r\n"));
        assert!(mime.contains("Content-Transfer-Encoding: base64\r\n\r\n"));
        let body = mime.split("\r\n\r\n").nth(1).unwrap();
        let decoded = STANDARD.decode(body.trim()).unwrap();
        assert_eq!(String::from_utf8(decoded).unwrap(), "Привет, Боб!");
    }

    #[test]
    fn non_ascii_subject_is_rfc2047_encoded() {
        let mut message = input();
        message.subject = "Привет из Mail Launcher".into();
        let mime = decode_raw(&build_raw_message("me@example.com", &message).unwrap());
        assert!(mime.contains("Subject: =?UTF-8?B?"));
        assert!(!mime.contains("Subject: Привет"));
    }

    #[test]
    fn reply_headers_and_cc_bcc_are_preserved() {
        let mut message = input();
        message.cc = "carol@example.com".into();
        message.bcc = "dave@example.com".into();
        message.in_reply_to = Some("<abc@mail.gmail.com>".into());
        message.references = Some("<root@mail.gmail.com> <abc@mail.gmail.com>".into());
        let mime = decode_raw(&build_raw_message("me@example.com", &message).unwrap());
        assert!(mime.contains("Cc: carol@example.com\r\n"));
        assert!(mime.contains("Bcc: dave@example.com\r\n"));
        assert!(mime.contains("In-Reply-To: <abc@mail.gmail.com>\r\n"));
        assert!(mime.contains("References: <root@mail.gmail.com> <abc@mail.gmail.com>\r\n"));
    }

    #[test]
    fn header_injection_is_neutralized() {
        let mut message = input();
        message.subject = "Hi\r\nBcc: evil@example.com".into();
        let mime = decode_raw(&build_raw_message("me@example.com", &message).unwrap());
        assert!(mime.contains("Subject: Hi Bcc: evil@example.com\r\n"));
        assert!(!mime.contains("\r\nBcc: evil@example.com\r\n"));
    }

    #[test]
    fn missing_recipients_is_rejected() {
        let mut message = input();
        message.to.clear();
        let error = build_raw_message("me@example.com", &message).unwrap_err();
        assert!(error.to_string().contains("получателя"));
    }

    #[test]
    fn attachments_are_multipart_and_decodable() {
        let mut message = input();
        message.attachments = vec![SendAttachmentInput {
            filename: "отчёт.txt".into(),
            mime_type: "text/plain".into(),
            data_base64: STANDARD.encode(b"report data"),
        }];
        let mime = decode_raw(&build_raw_message("me@example.com", &message).unwrap());
        assert!(mime.contains("Content-Type: multipart/mixed; boundary=\"=_MailLauncher_"));
        assert!(mime.contains("filename=\"attachment\""));
        assert!(mime.contains("filename*=UTF-8''%D0%BE%D1%82%D1%87%D1%91%D1%82.txt"));
        let encoded_attachment = STANDARD.encode(b"report data");
        assert!(mime.contains(&encoded_attachment));
    }

    #[test]
    fn oversized_message_has_readable_error() {
        let mut message = input();
        let big = vec![b'a'; 4 * 1024 * 1024];
        message.attachments = vec![SendAttachmentInput {
            filename: "big.bin".into(),
            mime_type: "application/octet-stream".into(),
            data_base64: STANDARD.encode(big),
        }];
        let error = build_raw_message("me@example.com", &message).unwrap_err();
        assert!(error.to_string().contains("слишком большое"));
    }

    #[test]
    fn decode_base64_accepts_standard_and_url_safe() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(decode_base64("aGVsbG8").unwrap(), b"hello");
        assert_eq!(decode_base64("aGVsbG8_").unwrap(), b"hello?");
        assert!(decode_base64("!!!not-base64!!!").is_err());
    }
}

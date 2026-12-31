use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use encoding_rs::{Encoding, UTF_8};

/// Decodes RFC 2047 encoded words (`=?UTF-8?B?...?=`, `=?windows-1251?Q?...?=`)
/// as returned in Gmail header values. Unknown or malformed words are left intact.
pub fn decode_rfc2047(input: &str) -> String {
    let unfolded = input.replace("\r\n", " ").replace('\n', " ");
    if !unfolded.contains("=?") {
        return unfolded;
    }
    let bytes = unfolded.as_bytes();
    let mut output = String::with_capacity(unfolded.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"=?")
            && let Some((decoded, end)) = parse_encoded_word(&unfolded, index)
        {
            output.push_str(&decoded);
            index = end;
            // Whitespace between adjacent encoded words is not part of the value.
            let mut lookahead = index;
            while lookahead < bytes.len() && matches!(bytes[lookahead], b' ' | b'\t') {
                lookahead += 1;
            }
            if lookahead < bytes.len() && bytes[lookahead..].starts_with(b"=?") {
                index = lookahead;
            }
            continue;
        }
        let Some(ch) = unfolded[index..].chars().next() else {
            break;
        };
        output.push(ch);
        index += ch.len_utf8();
    }
    output
}

fn parse_encoded_word(input: &str, start: usize) -> Option<(String, usize)> {
    let rest = &input[start + 2..];
    let charset_end = rest.find('?')?;
    let charset = &rest[..charset_end];
    if charset.is_empty() {
        return None;
    }
    let after_charset = &rest[charset_end + 1..];
    let mut chars = after_charset.chars();
    let encoding = chars.next()?;
    if chars.next()? != '?' {
        return None;
    }
    let text_start = charset_end + 1 + 2;
    let encoded_text_and_rest = &rest[text_start..];
    let text_end = encoded_text_and_rest.find("?=")?;
    let encoded_text = &encoded_text_and_rest[..text_end];
    let bytes = match encoding {
        'B' | 'b' => decode_b(encoded_text)?,
        'Q' | 'q' => decode_q(encoded_text),
        _ => return None,
    };
    let encoding = Encoding::for_label(charset.trim().as_bytes()).unwrap_or(UTF_8);
    let (decoded, _, _) = encoding.decode(&bytes);
    let end = start + 2 + text_start + text_end + 2;
    Some((decoded.into_owned(), end))
}

fn decode_b(text: &str) -> Option<Vec<u8>> {
    let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
    let padding = (4 - compact.len() % 4) % 4;
    let padded = format!("{compact}{}", "=".repeat(padding));
    STANDARD.decode(padded).ok()
}

fn decode_q(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'_' => {
                output.push(b' ');
                index += 1;
            }
            b'=' if index + 2 < bytes.len() => {
                let high = hex_value(bytes[index + 1]);
                let low = hex_value(bytes[index + 2]);
                if let (Some(high), Some(low)) = (high, low) {
                    output.push((high << 4) | low);
                    index += 3;
                } else {
                    output.push(b'=');
                    index += 1;
                }
            }
            byte => {
                output.push(byte);
                index += 1;
            }
        }
    }
    output
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Gmail returns `snippet` HTML-escaped; decode the common named and numeric
/// entities so the UI can display it as plain text.
pub fn unescape_html(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(position) = rest.find('&') {
        output.push_str(&rest[..position]);
        let after = &rest[position..];
        if let Some(semicolon) = after[1..].find(';').map(|offset| offset + 1) {
            let entity = &after[1..semicolon];
            if entity.len() <= 12
                && let Some(decoded) = decode_entity(entity)
            {
                output.push_str(&decoded);
                rest = &after[semicolon + 1..];
                continue;
            }
        }
        output.push('&');
        rest = &after[1..];
    }
    output.push_str(rest);
    output
}

fn decode_entity(entity: &str) -> Option<String> {
    match entity {
        "amp" => return Some("&".into()),
        "lt" => return Some("<".into()),
        "gt" => return Some(">".into()),
        "quot" => return Some("\"".into()),
        "apos" => return Some("'".into()),
        "nbsp" => return Some(" ".into()),
        _ => {}
    }
    let numeric = entity.strip_prefix('#')?;
    let (radix, digits) = if let Some(hex) = numeric.strip_prefix(['x', 'X']) {
        (16, hex)
    } else {
        (10, numeric)
    };
    let value = u32::from_str_radix(digits, radix).ok()?;
    char::from_u32(value).map(|ch| ch.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_base64_subject() {
        let encoded = format!("=?UTF-8?B?{}?=", STANDARD.encode("Привет, мир!"));
        assert_eq!(decode_rfc2047(&encoded), "Привет, мир!");
    }

    #[test]
    fn decodes_q_encoding_and_underscores() {
        let encoded = "=?UTF-8?Q?Hello_=D0=BC=D0=B8=D1=80?=";
        assert_eq!(decode_rfc2047(encoded), "Hello мир");
    }

    #[test]
    fn decodes_windows_1251() {
        // "Привет" in windows-1251.
        let cp1251 = [0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2];
        let encoded = format!("=?windows-1251?B?{}?=", STANDARD.encode(cp1251));
        assert_eq!(decode_rfc2047(&encoded), "Привет");
    }

    #[test]
    fn adjacent_words_join_without_extra_space() {
        let first = format!("=?UTF-8?B?{}?=", STANDARD.encode("Доброе "));
        let second = format!("=?UTF-8?B?{}?=", STANDARD.encode("утро"));
        assert_eq!(
            decode_rfc2047(&format!("{first}\r\n {second}")),
            "Доброе утро"
        );
    }

    #[test]
    fn display_name_and_address_are_decoded() {
        let name = format!("=?UTF-8?B?{}?=", STANDARD.encode("Алиса"));
        assert_eq!(
            decode_rfc2047(&format!("{name} <alice@example.com>")),
            "Алиса <alice@example.com>"
        );
    }

    #[test]
    fn plain_and_malformed_values_are_unchanged() {
        assert_eq!(
            decode_rfc2047("Hello <bob@example.com>"),
            "Hello <bob@example.com>"
        );
        assert_eq!(
            decode_rfc2047("=?UTF-8?B?not-base64?="),
            "=?UTF-8?B?not-base64?="
        );
        assert_eq!(decode_rfc2047("a =? b"), "a =? b");
    }

    #[test]
    fn unescapes_gmail_snippets() {
        assert_eq!(
            unescape_html("It&#39;s &quot;fine&quot; &amp; &lt;ok&gt; &#x2713;"),
            "It's \"fine\" & <ok> ✓"
        );
        assert_eq!(
            unescape_html("no entities & unknown &amp;"),
            "no entities & unknown &"
        );
        assert_eq!(unescape_html("Привет &#1055;"), "Привет П");
    }
}

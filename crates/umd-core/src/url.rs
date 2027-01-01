//! Link destinations.

use crate::parser::ParserOptions;
use crate::sanitizer::{is_allowed_url, scheme};

/// Split the text between the parentheses of a link into its destination and
/// title. The title is the last `"…"`, and everything before it, including
/// spaces, is the destination.
pub(crate) fn split_title(inner: &str) -> (&str, Option<String>) {
    let inner = inner.trim();
    let split = || {
        let body = inner.strip_suffix('"')?;
        let bytes = body.as_bytes();
        let open = (1..bytes.len()).rev().find(|&i| {
            let escapes = bytes[..i].iter().rev().take_while(|b| **b == b'\\').count();
            bytes[i] == b'"' && escapes % 2 == 0
        })?;
        body[..open]
            .ends_with([' ', '\t', '\n'])
            .then(|| (body[..open].trim_end(), unescape(&body[open + 1..])))
    };
    match split() {
        Some((destination, title)) => (destination, Some(title)),
        None => (inner, None),
    }
}

/// Remove backslashes in front of ASCII punctuation.
pub(crate) fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match chars.peek() {
            Some(next) if ch == '\\' && next.is_ascii_punctuation() => out.extend(chars.next()),
            _ => out.push(ch),
        }
    }
    out
}

/// Turn a written destination into an attribute value (not yet escaped for
/// HTML). `None` when its scheme is forbidden.
pub(crate) fn resolve(destination: &str, options: &ParserOptions) -> Option<String> {
    let destination = destination.trim();
    let destination = destination
        .strip_prefix('<')
        .and_then(|d| d.strip_suffix('>'))
        .unwrap_or(destination);
    let url = unescape(destination);
    if !is_allowed_url(&url, &options.allowed_schemes) {
        return None;
    }
    let mut url = encode(&url);
    if let Some(scheme) = scheme(&url) {
        // Only when the scheme is written plainly, which `encode` preserves.
        if url.is_char_boundary(scheme.len()) && url[..scheme.len()].eq_ignore_ascii_case(&scheme) {
            url.replace_range(..scheme.len(), &scheme);
        }
    }
    if let Some(base) = &options.base_url
        && url.starts_with('/')
        && !url.starts_with("//")
    {
        url.insert_str(0, base.trim_end_matches('/'));
    }
    Some(url)
}

/// Percent-encode what may not appear in a URL. Existing escapes are kept,
/// and so is a Unicode host, which browsers convert themselves.
pub(crate) fn encode(url: &str) -> String {
    let authority = authority(url).map_or(0..0, |(start, host)| start..start + host.len());
    let bytes = url.as_bytes();
    let mut out = String::with_capacity(url.len());
    for (i, ch) in url.char_indices() {
        let keep = match ch {
            '%' => {
                bytes.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
                    && bytes.get(i + 2).is_some_and(u8::is_ascii_hexdigit)
            }
            '"' | '<' | '>' | '\\' | '`' | '{' | '}' | '|' | '^' => false,
            _ if ch.is_ascii() => ch.is_ascii_graphic(),
            _ => authority.contains(&i),
        };
        if keep {
            out.push(ch);
        } else {
            for byte in ch.encode_utf8(&mut [0; 4]).bytes() {
                out += &format!("%{byte:02X}");
            }
        }
    }
    out
}

/// Offset and text of the authority (`user@host:port`).
fn authority(url: &str) -> Option<(usize, &str)> {
    let start = match url.find("://") {
        Some(at) if url[..at].bytes().all(|b| b.is_ascii_alphanumeric()) => at + 3,
        _ if url.starts_with("//") => 2,
        _ => return None,
    };
    let rest = &url[start..];
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    Some((start, &rest[..end]))
}

/// The host is internationalized, so it may imitate another one.
pub(crate) fn is_idn(url: &str) -> bool {
    authority(url).is_some_and(|(_, authority)| {
        let host = authority.rsplit('@').next().unwrap_or(authority);
        !host.is_ascii()
            || host.contains('%')
            || host
                .split('.')
                .any(|label| label.to_ascii_lowercase().starts_with("xn--"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolved(destination: &str) -> Option<String> {
        resolve(destination, &ParserOptions::default())
    }

    #[test]
    fn titles() {
        for (inner, destination, title) in [
            ("/x", "/x", None),
            ("/Markdown Link \"title\"", "/Markdown Link", Some("title")),
            ("/Say \"hello\"", "/Say", Some("hello")),
            ("/x \"a\" \"b\"", "/x \"a\"", Some("b")),
            (r#"/x "a \"b\"""#, "/x", Some("a \"b\"")),
            ("/x\"a\"", "/x\"a\"", None),
        ] {
            assert_eq!(
                split_title(inner),
                (destination, title.map(str::to_string)),
                "{inner}"
            );
        }
    }

    #[test]
    fn encoding() {
        assert_eq!(resolved("/Markdown Link").unwrap(), "/Markdown%20Link");
        assert_eq!(resolved("/Markdown%20Link").unwrap(), "/Markdown%20Link");
        assert_eq!(resolved("/100%").unwrap(), "/100%25");
        assert_eq!(resolved("HTTPS://e.com/A").unwrap(), "https://e.com/A");
        assert_eq!(
            resolved("https://日本.jp/あ").unwrap(),
            "https://日本.jp/%E3%81%82"
        );
        assert_eq!(resolved("java\tscript:x"), None);
    }
}

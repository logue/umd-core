//! Characters and URL schemes that UMD forbids.
//!
//! There is no HTML sanitizer: UMD has no syntax for tags, so `<` in the
//! source is always text and is escaped when rendered.

use std::borrow::Cow;

/// BiDi control characters, which can make text read differently from what it
/// contains. `&bdi(ltr){…};` and `&bdo(rtl){…};` are the supported way to set
/// a direction.
fn is_bidi_control(ch: char) -> bool {
    matches!(ch, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// C0 controls except tab, line feed and carriage return; DEL; C1 controls.
fn is_control(ch: char) -> bool {
    ch.is_control() && !matches!(ch, '\t' | '\n' | '\r')
}

/// Zero-width and blank-looking characters.
fn is_invisible(ch: char) -> bool {
    matches!(
        ch,
        '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}' | '\u{3164}'
    )
}

pub(crate) fn is_forbidden(ch: char, allow_controls: bool) -> bool {
    is_invisible(ch) || (!allow_controls && (is_bidi_control(ch) || is_control(ch)))
}

/// Remove forbidden characters from `input`.
///
/// ```
/// use umd::sanitizer::sanitize;
///
/// assert_eq!(sanitize("Hello\u{200B}World"), "HelloWorld");
/// assert_eq!(sanitize("a\u{202E}b"), "ab");
/// ```
pub fn sanitize(input: &str) -> Cow<'_, str> {
    if input.contains(|c| is_forbidden(c, false)) {
        Cow::Owned(input.chars().filter(|c| !is_forbidden(*c, false)).collect())
    } else {
        Cow::Borrowed(input)
    }
}

/// Lowercase scheme of `url`, ignoring the whitespace and control characters
/// that browsers ignore.
pub(crate) fn scheme(url: &str) -> Option<String> {
    let mut scheme = String::new();
    for ch in url.chars() {
        match ch {
            ':' => return (!scheme.is_empty()).then_some(scheme),
            _ if ch.is_ascii_alphabetic()
                || (!scheme.is_empty()
                    && (ch.is_ascii_digit() || matches!(ch, '+' | '-' | '.'))) =>
            {
                scheme.push(ch.to_ascii_lowercase());
            }
            _ if ch <= ' ' || is_forbidden(ch, false) => {}
            _ => return None,
        }
    }
    None
}

/// Whether a link to `url` may be created. `javascript:` and `vbscript:` are
/// always refused; `data:`, `blob:` and `file:` are refused unless listed in
/// `allowed`.
pub(crate) fn is_allowed_url(url: &str, allowed: &[String]) -> bool {
    match scheme(url).as_deref() {
        Some("javascript" | "vbscript") => false,
        Some(name @ ("data" | "blob" | "file")) => {
            allowed.iter().any(|a| a.eq_ignore_ascii_case(name))
        }
        _ => true,
    }
}

/// Replace a URL that has a forbidden scheme with `#blocked-url`.
///
/// ```
/// use umd::sanitizer::sanitize_url;
///
/// assert_eq!(sanitize_url("https://example.com"), "https://example.com");
/// assert_eq!(sanitize_url("JaVaScRiPt:alert(1)"), "#blocked-url");
/// assert_eq!(sanitize_url("spotify:track:123"), "spotify:track:123");
/// ```
pub fn sanitize_url(url: &str) -> Cow<'_, str> {
    if is_allowed_url(url, &[]) {
        sanitize(url)
    } else {
        Cow::Borrowed("#blocked-url")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schemes_are_detected_through_obfuscation() {
        for url in [
            "javascript:x",
            " JavaScript:x",
            "java\tscript:x",
            "java\nscript:x",
            "\u{1}javascript:x",
            "vbscript:x",
            "data:text/html,x",
            "blob:x",
            "file:///etc/passwd",
        ] {
            assert!(!is_allowed_url(url, &[]), "{url:?}");
        }
        for url in ["/a:b", "#a:b", "?a:b", "a/b:c", "mailto:a@b.c", "ftp://x"] {
            assert!(is_allowed_url(url, &[]), "{url:?}");
        }
    }

    #[test]
    fn only_the_optional_schemes_can_be_allowed() {
        let allowed = ["data".to_string(), "javascript".to_string()];
        assert!(is_allowed_url("data:x", &allowed));
        assert!(!is_allowed_url("blob:x", &allowed));
        assert!(!is_allowed_url("javascript:x", &allowed));
    }
}

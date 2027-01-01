//! Code blocks and inline code.
//!
//! The content is never interpreted. Highlighting and diagrams are up to the
//! host, which finds them by the `language-*` class.

use crate::html::{escape, escape_text};

/// Split a fence info string into language and file name (`lang:file`).
fn parse_info(info: &str) -> (Option<&str>, Option<&str>) {
    if !info.contains(char::is_whitespace)
        && let Some((language, file)) = info.split_once(':')
        && !file.is_empty()
    {
        return (Some(language).filter(|l| !l.is_empty()), Some(file));
    }
    (info.split_whitespace().next(), None)
}

/// Render a fenced code block. `class` is an extra class for the figure.
pub(crate) fn block(info: &str, text: &str, class: &str) -> String {
    let (language, file) = parse_info(info);
    let caption = file.map_or_else(String::new, |file| {
        format!(
            "<figcaption class=\"umd-code-filename\">{}</figcaption>",
            escape_text(file)
        )
    });
    let text = escape_text(text);
    let code = match language {
        Some(language) => format!(
            "<pre><code class=\"language-{}\">{text}</code></pre>",
            escape(language)
        ),
        // HTML ignores a newline right after <pre>.
        None if text.starts_with('\n') => format!("<pre>\n{text}</pre>"),
        None => format!("<pre>{text}</pre>"),
    };
    let space = if class.is_empty() { "" } else { " " };
    format!("<figure class=\"umd-code-block{space}{class}\">{caption}{code}</figure>")
}

/// Render inline code, with a swatch when it is a CSS color.
pub(crate) fn inline(text: &str, swatch_icon: &str) -> String {
    let color = text.trim();
    let swatch = if is_color(color) {
        format!(
            "<span class=\"inline-code-color\" style=\"background-color: {color};\">{swatch_icon}</span>"
        )
    } else {
        String::new()
    };
    format!("<code>{swatch}{}</code>", escape_text(text))
}

fn is_color(text: &str) -> bool {
    if let Some(hex) = text.strip_prefix('#') {
        return matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit());
    }
    let Some((function, values)) = text.strip_suffix(')').and_then(|t| t.split_once('(')) else {
        return false;
    };
    let function = function.to_ascii_lowercase();
    let values: Vec<&str> = values.split(',').map(str::trim).collect();
    let (channels, alpha) = values.split_at(values.len().min(3));
    let hsl = function.starts_with("hsl");
    let in_range = |(i, value): (usize, &&str)| {
        let (value, max) = match (hsl, i) {
            (false, _) => (*value, 255),
            (true, 0) => (*value, 360),
            (true, _) => match value.strip_suffix('%') {
                Some(value) => (value, 100),
                None => return false,
            },
        };
        value.bytes().all(|b| b.is_ascii_digit()) && value.parse::<u16>().is_ok_and(|v| v <= max)
    };
    let alpha_ok = match (function.as_str(), alpha) {
        ("rgb" | "hsl", []) => true,
        ("rgba" | "hsla", [alpha]) => {
            alpha.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                && alpha.parse::<f32>().is_ok_and(|v| v <= 1.0)
        }
        _ => false,
    };
    alpha_ok && channels.len() == 3 && channels.iter().enumerate().all(in_range)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        for color in [
            "#fff",
            "#FFCE44",
            "#ffce4480",
            "rgb(255,0,0)",
            "RGBA(0,255,0,.4)",
            "hsl(100, 10%, 10%)",
            "hsla(360, 24%, 40%, 1.0)",
        ] {
            assert!(is_color(color), "{color}");
        }
        for text in [
            "#ff",
            "#ggg",
            "rgb(256,0,0)",
            "rgb(0,0)",
            "rgb(0,0,0,1)",
            "hsl(1,2,3)",
            "rgba(0,0,0,2)",
            "rgb(0,0,0);x:y(1)",
            "not-a-color",
        ] {
            assert!(!is_color(text), "{text}");
        }
    }
}

//! Color, size and alignment vocabulary.
//!
//! Shared by `&color()` / `&size()`, the `COLOR(): SIZE(): CENTER:` line
//! prefixes and table cells, so a value means the same thing everywhere.

use crate::html::escape;
use crate::parser::ParserOptions;

/// Classes and inline styles for one element.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Style {
    pub classes: Vec<String>,
    pub styles: Vec<String>,
}

impl Style {
    pub fn is_empty(&self) -> bool {
        self.classes.is_empty() && self.styles.is_empty()
    }

    /// ` class="…" style="…"`, or nothing.
    pub fn attributes(&self) -> String {
        let mut out = String::new();
        if !self.classes.is_empty() {
            out += &format!(" class=\"{}\"", escape(&self.classes.join(" ")));
        }
        if !self.styles.is_empty() {
            out += &format!(" style=\"{}\"", escape(&self.styles.join("; ")));
        }
        out
    }

    /// Add a color. `Err` when the value is not allowed.
    fn color(&mut self, value: &str, background: bool, options: &ParserOptions) -> Result<(), ()> {
        if value.is_empty() || value == "inherit" {
            return Ok(());
        }
        if options.colors.iter().any(|c| c == value) && is_class_token(value) {
            let prefix = if background { "umd-bg" } else { "umd-color" };
            self.classes.push(format!("{prefix}-{value}"));
            return Ok(());
        }
        let hex = value.strip_prefix('#').filter(|digits| {
            matches!(digits.len(), 3 | 6) && digits.bytes().all(|b| b.is_ascii_hexdigit())
        });
        if options.allow_hex_colors && hex.is_some() {
            let property = if background {
                "background-color"
            } else {
                "color"
            };
            self.styles.push(format!("{property}: {value}"));
            return Ok(());
        }
        Err(())
    }

    /// Add a font size. `Err` when the value is not allowed.
    fn size(&mut self, value: &str, options: &ParserOptions) -> Result<(), ()> {
        if options.sizes.iter().any(|s| s == value) && is_class_token(value) {
            self.classes.push(format!("umd-text-size-{value}"));
            return Ok(());
        }
        let number = ["rem", "em", "px"]
            .iter()
            .find_map(|unit| value.strip_suffix(unit))
            .unwrap_or(value);
        if options.allow_custom_font_size && is_number(number) {
            let unit = if number == value { "rem" } else { "" };
            self.styles.push(format!("font-size: {value}{unit}"));
            return Ok(());
        }
        Err(())
    }
}

fn is_class_token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn is_number(value: &str) -> bool {
    value.starts_with(|c: char| c.is_ascii_digit())
        && value.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && value.parse::<f64>().is_ok()
}

/// `None` when either color is not allowed.
pub(crate) fn colors(text: &str, background: &str, options: &ParserOptions) -> Option<Style> {
    let mut style = Style::default();
    style.color(text, false, options).ok()?;
    style.color(background, true, options).ok()?;
    Some(style)
}

/// `None` when the size is not allowed.
pub(crate) fn size(value: &str, options: &ParserOptions) -> Option<Style> {
    let mut style = Style::default();
    style.size(value, options).ok()?;
    Some(style)
}

/// Inline-direction keywords, which also place a whole block when they stand
/// alone on a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    Start,
    Center,
    End,
    Justify,
}

impl Placement {
    pub fn text_class(self) -> &'static str {
        match self {
            Self::Start => "umd-start",
            Self::Center => "umd-center",
            Self::End => "umd-end",
            Self::Justify => "umd-justify",
        }
    }

    /// Class for blocks that fill the available width by default.
    pub fn block_class(self) -> &'static str {
        match self {
            Self::Start => "umd-block-auto",
            Self::Center => "umd-block-center",
            Self::End => "umd-block-auto umd-block-end",
            Self::Justify => "umd-block-justify",
        }
    }

    /// Class for the figure around media, which has its own width.
    pub fn media_class(self) -> &'static str {
        match self {
            Self::Start => "umd-block-start",
            Self::Center => "umd-inline-center",
            Self::End => "umd-block-end",
            Self::Justify => "umd-block-justify",
        }
    }
}

const PLACEMENTS: [(&str, Placement); 4] = [
    ("START:", Placement::Start),
    ("CENTER:", Placement::Center),
    ("END:", Placement::End),
    ("JUSTIFY:", Placement::Justify),
];

const KEYWORDS: [(&str, &str); 5] = [
    ("TRUNCATE:", "umd-truncate"),
    ("V-START:", "umd-v-start"),
    ("V-CENTER:", "umd-v-center"),
    ("V-END:", "umd-v-end"),
    ("BASELINE:", "umd-v-baseline"),
];

/// A line that consists only of a placement keyword.
pub(crate) fn placement(line: &str) -> Option<Placement> {
    let line = line.trim();
    PLACEMENTS
        .iter()
        .find(|(keyword, _)| *keyword == line)
        .map(|(_, placement)| *placement)
}

/// Strip decoration prefixes, in any order. `None` if there are none.
pub(crate) fn strip_prefixes<'a>(
    line: &'a str,
    options: &ParserOptions,
) -> Option<(Style, &'a str)> {
    let mut style = Style::default();
    let mut rest = line.trim_start();
    let start = rest.len();
    loop {
        if let Some((value, after)) = function_prefix(rest, "COLOR(") {
            let (text, background) = value.split_once(',').unwrap_or((value, ""));
            style.extend(colors(text.trim(), background.trim(), options));
            rest = after;
        } else if let Some((value, after)) = function_prefix(rest, "SIZE(") {
            style.extend(size(value.trim(), options));
            rest = after;
        } else if let Some((after, class)) = KEYWORDS
            .iter()
            .find_map(|(keyword, class)| Some((rest.strip_prefix(keyword)?, *class)))
            .or_else(|| {
                PLACEMENTS
                    .iter()
                    .find_map(|(keyword, p)| Some((rest.strip_prefix(keyword)?, p.text_class())))
            })
        {
            style.classes.push(class.to_string());
            rest = after;
        } else {
            return (rest.len() < start).then_some((style, rest));
        }
        rest = rest.trim_start();
    }
}

impl Style {
    fn extend(&mut self, other: Option<Style>) {
        if let Some(other) = other {
            self.classes.extend(other.classes);
            self.styles.extend(other.styles);
        }
    }
}

fn function_prefix<'a>(text: &'a str, name: &str) -> Option<(&'a str, &'a str)> {
    text.strip_prefix(name)?.split_once("):")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_combine_in_any_order() {
        let options = ParserOptions::default();
        let (style, rest) =
            strip_prefixes("SIZE(lg): COLOR(blue,gray): CENTER: Text", &options).unwrap();
        assert_eq!(rest, "Text");
        assert_eq!(
            style.classes,
            [
                "umd-text-size-lg",
                "umd-color-blue",
                "umd-bg-gray",
                "umd-center"
            ]
        );
        assert!(strip_prefixes("Text CENTER: x", &options).is_none());
    }

    #[test]
    fn custom_sizes_cannot_inject_css() {
        let options = ParserOptions {
            allow_custom_font_size: true,
            ..Default::default()
        };
        assert_eq!(size("1.5", &options).unwrap().styles, ["font-size: 1.5rem"]);
        assert_eq!(size("14px", &options).unwrap().styles, ["font-size: 14px"]);
        for value in ["1px;color:red", "url(x)px", "px", "", "1.2.3", "inf"] {
            assert!(size(value, &options).is_none(), "{value}");
        }
    }
}

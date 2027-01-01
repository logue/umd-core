//! Universal Markdown parser.
//!
//! UMD is an extensible markup language whose basis is the plugin call.
//! Markdown's inline notation is shorthand for it: `**text**` means
//! `&strong(){text};`.
//!
//! - Standard plugins (`&color()`, `@detail()`, …) become HTML directly.
//! - Any other plugin becomes an inert `<template>` for the host to expand.
//! - There is no syntax for HTML tags, so `<` in the source is always text.
//! - Code blocks take precedence over everything and are never interpreted.
//!
//! # Example
//!
//! ```
//! assert_eq!(umd::parse("**x**"), umd::parse("&strong(){x};"));
//! ```
//!
//! # WASM usage
//!
//! ```javascript
//! import init, { parse } from './umd.js';
//!
//! await init();
//! const html = parse('# Hello World');
//! ```

use serde::Deserialize;
use wasm_bindgen::prelude::*;

mod code;
mod decoration;
pub mod frontmatter;
mod html;
pub mod media;
pub mod parser;
mod render;
pub mod sanitizer;
mod standard;
mod syntax;
mod url;

/// Parse result with optional frontmatter and footnotes
#[derive(Debug, Clone)]
pub struct ParseResult {
    /// The rendered HTML content (body only, footnotes are separate)
    pub html: String,
    /// Optional frontmatter data
    pub frontmatter: Option<frontmatter::Frontmatter>,
    /// Footnotes HTML (if any footnotes are present)
    pub footnotes: Option<String>,
}

/// Parse Universal Markdown and convert to HTML
///
/// This function extracts frontmatter (if present) and parses the content.
/// Returns merged HTML of body and footnotes (if any).
///
/// # Arguments
///
/// * `input` - The Universal Markdown source text
///
/// # Returns
///
/// HTML string (frontmatter is removed from output, footnotes are appended)
///
/// # Examples
///
/// ```
/// use umd::parse;
///
/// let input = "# Heading\n\n**Bold** and *italic*[^1]\n\n[^1]: Footnote";
/// let html = parse(input);
/// assert!(html.contains("<h1 id="));
/// assert!(html.contains("<strong>"));
/// assert!(html.contains("Footnote"));
/// ```
pub fn parse(input: &str) -> String {
    let result = parse_with_frontmatter(input);
    if let Some(footnotes) = result.footnotes {
        format!("{}\n{}", result.html, footnotes)
    } else {
        result.html
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WasmIconsOptions {
    video: Option<String>,
    audio: Option<String>,
    download: Option<String>,
    color_swatch: Option<String>,
    note: Option<String>,
    tip: Option<String>,
    important: Option<String>,
    warning: Option<String>,
    caution: Option<String>,
    must: Option<String>,
    recommend: Option<String>,
    dont: Option<String>,
    never: Option<String>,
    example: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WasmParseOptions {
    gfm_extensions: Option<bool>,
    umd_extensions: Option<bool>,
    max_heading_level: Option<u8>,
    max_inline_nesting: Option<u8>,
    base_url: Option<String>,
    allow_fragment_extension_hint: Option<bool>,
    allow_hex_colors: Option<bool>,
    allow_custom_font_size: Option<bool>,
    allow_bidi_in_code_blocks: Option<bool>,
    colors: Option<Vec<String>>,
    sizes: Option<Vec<String>>,
    allowed_schemes: Option<Vec<String>>,
    icons: Option<WasmIconsOptions>,
}

fn parse_with_options_json(input: &str, options_json: Option<&str>) -> String {
    let mut options = parser::ParserOptions::default();

    if let Some(raw_json) = options_json {
        let trimmed = raw_json.trim();
        if !trimmed.is_empty()
            && let Ok(raw) = serde_json::from_str::<WasmParseOptions>(trimmed)
        {
            if let Some(value) = raw.gfm_extensions {
                options.gfm_extensions = value;
            }
            if let Some(value) = raw.umd_extensions {
                options.umd_extensions = value;
            }
            if let Some(value) = raw.max_heading_level {
                options.max_heading_level = value;
            }
            if let Some(value) = raw.max_inline_nesting {
                options.max_inline_nesting = Some(value);
            }
            if let Some(value) = raw.base_url {
                options.base_url = Some(value);
            }
            if let Some(value) = raw.allow_fragment_extension_hint {
                options.allow_fragment_extension_hint = value;
            }
            if let Some(value) = raw.allow_hex_colors {
                options.allow_hex_colors = value;
            }
            if let Some(value) = raw.allow_custom_font_size {
                options.allow_custom_font_size = value;
            }
            if let Some(value) = raw.allow_bidi_in_code_blocks {
                options.allow_bidi_in_code_blocks = value;
            }
            if let Some(value) = raw.colors {
                options.colors = value;
            }
            if let Some(value) = raw.sizes {
                options.sizes = value;
            }
            if let Some(value) = raw.allowed_schemes {
                options.allowed_schemes = value;
            }
            if let Some(icons) = raw.icons {
                if let Some(value) = icons.video {
                    options.icons.video = value;
                }
                if let Some(value) = icons.audio {
                    options.icons.audio = value;
                }
                if let Some(value) = icons.download {
                    options.icons.download = value;
                }
                if let Some(value) = icons.color_swatch {
                    options.icons.color_swatch = value;
                }
                if let Some(value) = icons.note {
                    options.icons.note = value;
                }
                if let Some(value) = icons.tip {
                    options.icons.tip = value;
                }
                if let Some(value) = icons.important {
                    options.icons.important = value;
                }
                if let Some(value) = icons.warning {
                    options.icons.warning = value;
                }
                if let Some(value) = icons.caution {
                    options.icons.caution = value;
                }
                if let Some(value) = icons.must {
                    options.icons.must = value;
                }
                if let Some(value) = icons.recommend {
                    options.icons.recommend = value;
                }
                if let Some(value) = icons.dont {
                    options.icons.dont = value;
                }
                if let Some(value) = icons.never {
                    options.icons.never = value;
                }
                if let Some(value) = icons.example {
                    options.icons.example = value;
                }
            }
        }
    }

    let result = parse_with_frontmatter_opts(input, &options);
    if let Some(footnotes) = result.footnotes {
        format!("{}\n{}", result.html, footnotes)
    } else {
        result.html
    }
}

/// Parse Universal Markdown and return HTML with frontmatter
///
/// This function extracts frontmatter and returns it separately from the HTML content.
///
/// # Arguments
///
/// * `input` - The Universal Markdown source text
///
/// # Returns
///
/// ParseResult containing HTML and optional frontmatter
///
/// # Examples
///
/// ```
/// use umd::parse_with_frontmatter;
///
/// let input = "---\ntitle: Test\n---\n\n# Content";
/// let result = parse_with_frontmatter(input);
/// assert!(result.frontmatter.is_some());
/// assert!(result.html.contains("<h1 id="));
/// ```
pub fn parse_with_frontmatter(input: &str) -> ParseResult {
    let options = parser::ParserOptions::default();
    parse_with_frontmatter_opts(input, &options)
}

/// Parse Universal Markdown and return HTML with frontmatter and custom options
///
/// This function extracts frontmatter and returns it separately from the HTML content,
/// with support for custom parser options (e.g., base_url for URL resolution).
///
/// # Arguments
///
/// * `input` - The Universal Markdown source text
/// * `options` - Parser configuration options
///
/// # Returns
///
/// ParseResult containing HTML and optional frontmatter
///
/// # Examples
///
/// ```
/// use umd::{parse_with_frontmatter_opts, parser::ParserOptions};
///
/// let input = "[link](/docs)";
/// let mut opts = ParserOptions::default();
/// opts.base_url = Some("/app".to_string());
/// let result = parse_with_frontmatter_opts(input, &opts);
/// assert!(result.html.contains(r#"href="/app/docs""#));
/// ```
pub fn parse_with_frontmatter_opts(input: &str, options: &parser::ParserOptions) -> ParseResult {
    let (frontmatter, content) = frontmatter::extract_frontmatter(input);
    let (html, footnotes) = render::document(&content, options);
    ParseResult {
        html,
        frontmatter,
        footnotes,
    }
}

/// WASM-exposed API for parsing Universal Markdown
///
/// This is the main entry point when using the library from JavaScript/WebAssembly.
///
/// The second argument is optional JSON options in camelCase.
///
/// Supported options:
/// - `gfmExtensions`: boolean
/// - `umdExtensions`: boolean
/// - `maxHeadingLevel`: number
/// - `maxInlineNesting`: number (default: 5)
/// - `baseUrl`: string
/// - `allowFragmentExtensionHint`: boolean
/// - `allowHexColors`: boolean
/// - `allowCustomFontSize`: boolean — when false (default), `SIZE()`/`&size()`
///   only accept the keyword sizes `xs`/`sm`/`lg`/`xl` (mapped to the
///   `umd-text-size-*` classes); when true, arbitrary rem/px/unitless values
///   are also accepted and rendered as an inline `font-size` style.
/// - `allowBidiInCodeBlocks`: boolean
/// - `colors`, `sizes`: string[] — names accepted by `&color()` / `&size()`
/// - `allowedSchemes`: string[] — any of `data`, `blob`, `file`
/// - `icons`: object with `video`, `audio`, `download`, `colorSwatch`, `note`,
///   `tip`, `important`, `warning`, `caution`, `must`, `recommend`, `dont`,
///   `never`, `example`. Defaults render via the Iconify
///   [`<iconify-icon>`](https://iconify.design/docs/iconify-icon/) web
///   component using Google's Material Icons (`ic:` prefix); loading the
///   Iconify Icon script is the host app's responsibility.
///
/// # Arguments
///
/// * `input` - The Universal Markdown source text
///
/// # Returns
///
/// HTML string
///
/// # JavaScript Example
///
/// ```javascript
/// import init, { parse } from './umd.js';
///
/// await init();
/// const html = parse('# Hello World\n\nThis is **bold** text.');
/// const html2 = parse('# Link\n\n[docs](/docs)', JSON.stringify({
///   baseUrl: '/app',
///   maxInlineNesting: 4,
///   icons: {
///     colorSwatch: '<iconify-icon icon="ic:baseline-colorize" aria-hidden="true"></iconify-icon>'
///   }
/// }));
/// console.log(html);
/// ```
#[wasm_bindgen(js_name = parse)]
pub fn parse_wasm(input: &str, options_json: Option<String>) -> String {
    parse_with_options_json(input, options_json.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_parse() {
        let input = "Hello World";
        let output = parse(input);
        assert!(output.contains("Hello World"));
    }

    #[test]
    fn test_parse_with_options_json_base_url() {
        let input = "[docs](/guide)";
        let output = parse_with_options_json(input, Some(r#"{"baseUrl":"/app"}"#));
        assert!(output.contains(r#"href="/app/guide""#));
    }

    #[test]
    fn test_parse_with_options_json_icon_override() {
        let input = "`#ff0000`";
        let output = parse_with_options_json(
            input,
            Some(
                r#"{"icons":{"colorSwatch":"<span class=\"my-icon\" aria-hidden=\"true\"></span>"}}"#,
            ),
        );
        assert!(output.contains(r#"<span class="my-icon" aria-hidden="true"></span>"#));
    }

    #[test]
    fn test_parse_with_options_json_inline_nesting_limit() {
        let input = "&color(blue){&abbr(t){x};};";
        let output_from_json = parse_with_options_json(input, Some(r#"{"maxInlineNesting":1}"#));

        let mut options = parser::ParserOptions::default();
        options.max_inline_nesting = Some(1);
        let expected = parse_with_frontmatter_opts(input, &options);
        let expected_html = if let Some(footnotes) = expected.footnotes {
            format!("{}\n{}", expected.html, footnotes)
        } else {
            expected.html
        };

        assert_eq!(output_from_json, expected_html);
    }
}

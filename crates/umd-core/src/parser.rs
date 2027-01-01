//! Parser configuration and the rendering entry point.

/// Icon markup configuration
///
/// Values can include raw HTML (e.g.
/// `<iconify-icon icon="ic:baseline-videocam"></iconify-icon>`). These values
/// are inserted directly into the HTML output without sanitization — only use
/// trusted, developer-supplied values here.
///
/// Defaults render via [Iconify's `<iconify-icon>` web component](https://iconify.design/docs/iconify-icon/)
/// using Google's Material Icons set (`ic:` prefix). Consuming apps must load
/// the Iconify Icon script themselves (e.g. via the `iconify-icon` package or
/// its CDN build) for the default markup to render; override any field with a
/// different icon system (Bootstrap Icons, an inline SVG, etc.) as needed.
#[derive(Debug, Clone)]
pub struct Icons {
    /// Icon for video fallback download links.
    /// Default: `<iconify-icon icon="ic:baseline-videocam" aria-hidden="true"></iconify-icon>`
    pub video: String,
    /// Icon for audio fallback download links.
    /// Default: `<iconify-icon icon="ic:baseline-music-note" aria-hidden="true"></iconify-icon>`
    pub audio: String,
    /// Icon for downloadable file links.
    /// Default: `<iconify-icon icon="ic:baseline-file-download" aria-hidden="true"></iconify-icon>`
    pub download: String,
    /// Icon markup rendered inside the inline color swatch.
    /// Default: `<iconify-icon icon="ic:baseline-palette" aria-hidden="true"></iconify-icon>`
    pub color_swatch: String,
    /// Icon for `> [!NOTE]` / `> [!SUCCESS]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-info" aria-hidden="true"></iconify-icon>`
    pub note: String,
    /// Icon for `> [!TIP]` / `> [!INFO]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-lightbulb" aria-hidden="true"></iconify-icon>`
    pub tip: String,
    /// Icon for `> [!IMPORTANT]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-priority-high" aria-hidden="true"></iconify-icon>`
    pub important: String,
    /// Icon for `> [!WARNING]` / `> [!WARN]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-warning" aria-hidden="true"></iconify-icon>`
    pub warning: String,
    /// Icon for `> [!CAUTION]` / `> [!DANGER]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-report" aria-hidden="true"></iconify-icon>`
    pub caution: String,
    /// Icon for `> [!MUST]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-push-pin" aria-hidden="true"></iconify-icon>`
    pub must: String,
    /// Icon for `> [!RECOMMEND]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-thumb-up" aria-hidden="true"></iconify-icon>`
    pub recommend: String,
    /// Icon for `> [!DONT]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-block" aria-hidden="true"></iconify-icon>`
    pub dont: String,
    /// Icon for `> [!NEVER]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-do-not-disturb-on" aria-hidden="true"></iconify-icon>`
    pub never: String,
    /// Icon for `> [!EXAMPLE]` callouts.
    /// Default: `<iconify-icon icon="ic:baseline-description" aria-hidden="true"></iconify-icon>`
    pub example: String,
}

impl Default for Icons {
    fn default() -> Self {
        Self {
            video: r#"<iconify-icon icon="ic:baseline-videocam" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            audio: r#"<iconify-icon icon="ic:baseline-music-note" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            download:
                r#"<iconify-icon icon="ic:baseline-file-download" aria-hidden="true"></iconify-icon>"#
                    .to_string(),
            color_swatch: r#"<iconify-icon icon="ic:baseline-palette" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            note: r#"<iconify-icon icon="ic:baseline-info" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            tip: r#"<iconify-icon icon="ic:baseline-lightbulb" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            important:
                r#"<iconify-icon icon="ic:baseline-priority-high" aria-hidden="true"></iconify-icon>"#
                    .to_string(),
            warning: r#"<iconify-icon icon="ic:baseline-warning" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            caution: r#"<iconify-icon icon="ic:baseline-report" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            must: r#"<iconify-icon icon="ic:baseline-push-pin" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            recommend:
                r#"<iconify-icon icon="ic:baseline-thumb-up" aria-hidden="true"></iconify-icon>"#
                    .to_string(),
            dont: r#"<iconify-icon icon="ic:baseline-block" aria-hidden="true"></iconify-icon>"#
                .to_string(),
            never:
                r#"<iconify-icon icon="ic:baseline-do-not-disturb-on" aria-hidden="true"></iconify-icon>"#
                    .to_string(),
            example:
                r#"<iconify-icon icon="ic:baseline-description" aria-hidden="true"></iconify-icon>"#
                    .to_string(),
        }
    }
}

/// Parser configuration for Universal Markdown
#[derive(Debug, Clone)]
pub struct ParserOptions {
    /// Enable GitHub Flavored Markdown extensions
    pub gfm_extensions: bool,
    /// Enable Universal Markdown-specific extensions
    pub umd_extensions: bool,
    /// Maximum heading level (1-5 for Universal Markdown, 1-6 for standard Markdown)
    pub max_heading_level: u8,
    /// Base URL for resolving absolute paths (e.g., "/umd-core", "https://example.com/app")
    /// If set, absolute paths (starting with "/") will be prefixed with this base URL
    pub base_url: Option<String>,
    /// Allow media type detection from fragment extension hints like `#.png`.
    ///
    /// Disabled by default for safer behavior; enable only when you trust
    /// the source content and need extension-less URL fallback.
    pub allow_fragment_extension_hint: bool,
    /// Allow hex color values like `#FF5733` in UMD color syntax.
    ///
    /// Disabled by default to keep semantic-color syntax opt-in and avoid
    /// unintended CSS output from raw color literals.
    pub allow_hex_colors: bool,
    /// Maximum nesting depth of standard plugins, in block and inline form
    /// together. Markdown shorthand such as `**` counts, because it is a
    /// plugin call. A call nested deeper is output as its source text.
    ///
    /// With `None` or `Some(0)` only a fixed safety limit applies. The count
    /// starts again when the host parses the content of its own plugins.
    pub max_inline_nesting: Option<u8>,
    /// Icon configuration (media fallback links and inline code enhancements)
    pub icons: Icons,
    /// Keep BiDi and ASCII control characters inside fenced code blocks.
    ///
    /// By default they are removed everywhere, to prevent Trojan Source style
    /// spoofing. A host that enables this is responsible for sanitizing them.
    pub allow_bidi_in_code_blocks: bool,
    /// Allow arbitrary rem/px/unitless font sizes in `SIZE()`/`&size()` syntax.
    ///
    /// Disabled by default: only the keyword sizes `xs`/`sm`/`lg`/`xl`
    /// (mapped to the `umd-text-size-*` reference-CSS classes) are accepted,
    /// to prevent abuse in untrusted/chat contexts. Enable to also accept
    /// arbitrary values (e.g. `SIZE(3rem)`), rendered as an inline style.
    pub allow_custom_font_size: bool,
    /// Color names that `&color()` and `COLOR()` accept. `red` becomes the
    /// class `umd-color-red` or `umd-bg-red`; the actual color is up to CSS.
    pub colors: Vec<String>,
    /// Size names that `&size()` and `SIZE()` accept (`umd-text-size-*`).
    pub sizes: Vec<String>,
    /// URL schemes to allow in addition to the default. Only `data`, `blob`
    /// and `file` have an effect; `javascript` and `vbscript` are never
    /// allowed.
    pub allowed_schemes: Vec<String>,
}

/// Default color names: the 16 hues of `palette.scss`, black and white.
pub const DEFAULT_COLORS: [&str; 18] = [
    "black", "white", "blue", "indigo", "violet", "purple", "pink", "red", "orange", "amber",
    "yellow", "lime", "green", "teal", "cyan", "brown", "gray", "pewter",
];

/// Default size names.
pub const DEFAULT_SIZES: [&str; 4] = ["xs", "sm", "lg", "xl"];

impl Default for ParserOptions {
    fn default() -> Self {
        Self {
            gfm_extensions: true,
            umd_extensions: true,
            max_heading_level: 5,
            base_url: None,
            allow_fragment_extension_hint: false,
            allow_hex_colors: false,
            max_inline_nesting: Some(5),
            icons: Icons::default(),
            allow_bidi_in_code_blocks: false,
            allow_custom_font_size: false,
            colors: DEFAULT_COLORS.map(String::from).to_vec(),
            sizes: DEFAULT_SIZES.map(String::from).to_vec(),
            allowed_schemes: Vec::new(),
        }
    }
}

/// Convert a document without frontmatter to HTML, footnotes included.
///
/// ```
/// use umd::parser::{ParserOptions, parse_to_html};
///
/// let html = parse_to_html("**bold**", &ParserOptions::default());
/// assert_eq!(html, "<p><strong>bold</strong></p>");
/// ```
pub fn parse_to_html(input: &str, options: &ParserOptions) -> String {
    let (body, footnotes) = crate::render::document(input, options);
    match footnotes {
        Some(footnotes) => format!("{body}\n{footnotes}"),
        None => body,
    }
}

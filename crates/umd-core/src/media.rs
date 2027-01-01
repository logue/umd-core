//! Media file auto-detection and HTML generation
//!
//! This module provides functionality to detect media files by extension
//! and generate appropriate HTML5 media tags (video, audio, picture).

use std::path::Path;

use crate::html::escape;

/// Media type detected from file extension
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaType {
    Video,
    Audio,
    Image,
    Downloadable,
}

fn media_type_from_extension(ext: &str) -> Option<MediaType> {
    match ext {
        // Video extensions
        "mp4" | "webm" | "ogv" | "mov" | "avi" | "mkv" | "m4v" => Some(MediaType::Video),
        // Audio extensions
        "mp3" | "wav" | "ogg" | "oga" | "m4a" | "aac" | "flac" | "opus" | "weba" => {
            Some(MediaType::Audio)
        }
        // Image extensions
        "jpg" | "jpeg" | "png" | "gif" | "svg" | "webp" | "avif" | "bmp" | "ico" | "jxl"
        | "tif" | "tiff" => Some(MediaType::Image),
        // Downloadable file extensions
        // Archive formats
        "zip" | "tar" | "gz" | "7z" | "rar" | "bz2" | "xz" => Some(MediaType::Downloadable),
        // Document formats
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "odp" => {
            Some(MediaType::Downloadable)
        }
        // Text formats
        "txt" | "md" | "csv" | "json" | "xml" | "yaml" | "yml" | "toml" => {
            Some(MediaType::Downloadable)
        }
        // Executable formats
        "exe" | "dmg" | "deb" | "rpm" | "app" | "apk" | "msi" => Some(MediaType::Downloadable),
        _ => None,
    }
}

fn resolve_extension(url: &str, allow_fragment_extension_hint: bool) -> Option<String> {
    // 1) Prefer path extension from the actual URL path.
    let path = url.split('?').next()?.split('#').next()?;
    if let Some(ext) = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
    {
        return Some(ext);
    }

    // 2) Optionally allow fragment hint extension (e.g. `#.png`) for extension-less URLs.
    if !allow_fragment_extension_hint {
        return None;
    }

    let fragment = url.split('#').nth(1)?;
    let hinted = fragment.strip_prefix('.')?;
    if hinted.is_empty() || !hinted.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }

    Some(hinted.to_lowercase())
}

/// Detect media type from URL
///
/// # Arguments
///
/// * `url` - The URL to analyze (may include query parameters)
///
/// # Returns
///
/// `Some(MediaType)` if a known extension is found, `None` otherwise
///
/// # Examples
///
/// ```
/// use umd::media::detect_media_type;
/// use umd::media::MediaType;
///
/// assert_eq!(detect_media_type("video.mp4"), Some(MediaType::Video));
/// assert_eq!(detect_media_type("audio.mp3"), Some(MediaType::Audio));
/// assert_eq!(detect_media_type("image.png"), Some(MediaType::Image));
/// assert_eq!(detect_media_type("file.unknown"), None);
/// ```
pub fn detect_media_type(url: &str) -> Option<MediaType> {
    detect_media_type_with_hint(url, false)
}

/// Detect media type from URL with optional fragment extension hint support.
pub fn detect_media_type_with_hint(
    url: &str,
    allow_fragment_extension_hint: bool,
) -> Option<MediaType> {
    let ext = resolve_extension(url, allow_fragment_extension_hint)?;
    media_type_from_extension(ext.as_str())
}

/// Get MIME type for a file extension
///
/// # Arguments
///
/// * `url` - The URL to analyze
/// * `media_type` - The detected media type
///
/// # Returns
///
/// MIME type string
fn get_mime_type_with_hint(
    url: &str,
    media_type: &MediaType,
    allow_fragment_extension_hint: bool,
) -> String {
    let ext = resolve_extension(url, allow_fragment_extension_hint).unwrap_or_default();

    match media_type {
        MediaType::Video => match ext.as_str() {
            "mp4" => "video/mp4",
            "webm" => "video/webm",
            "ogv" | "ogg" => "video/ogg",
            "mov" => "video/quicktime",
            "avi" => "video/x-msvideo",
            "mkv" => "video/x-matroska",
            "m4v" => "video/x-m4v",
            _ => "video/mp4",
        },
        MediaType::Audio => match ext.as_str() {
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            "ogg" | "oga" => "audio/ogg",
            "m4a" => "audio/mp4",
            "aac" => "audio/aac",
            "flac" => "audio/flac",
            "opus" => "audio/opus",
            "weba" => "audio/webm",
            _ => "audio/mpeg",
        },
        MediaType::Image => match ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "gif" => "image/gif",
            "svg" => "image/svg+xml",
            "webp" => "image/webp",
            "avif" => "image/avif",
            "bmp" => "image/bmp",
            "ico" => "image/x-icon",
            "jxl" => "image/jxl",
            _ => "image/png",
        },
        MediaType::Downloadable => match ext.as_str() {
            "pdf" => "application/pdf",
            "zip" => "application/zip",
            "tar" => "application/x-tar",
            "gz" => "application/gzip",
            "json" => "application/json",
            "xml" => "application/xml",
            _ => "application/octet-stream",
        },
    }
    .to_string()
}

#[derive(Debug, Default)]
struct MediaAttributes {
    size: Option<MediaSize>,
    integrity: Vec<String>,
}

#[derive(Debug)]
enum MediaSize {
    Width(String),
    Dimensions(String, String),
}

fn parse_media_attributes(parameters: Option<&str>) -> MediaAttributes {
    let mut attributes = MediaAttributes::default();

    for token in parameters.unwrap_or_default().split(',').map(str::trim) {
        if token.is_empty() {
            continue;
        }

        if is_integrity(token) {
            attributes.integrity.push(token.to_string());
            continue;
        }

        let size = if let Some(width) = token.strip_suffix('%') {
            width
                .chars()
                .all(|c| c.is_ascii_digit())
                .then(|| MediaSize::Width(format!("{}%", width)))
        } else if let Some((width, height)) = token.split_once('x') {
            (width.chars().all(|c| c.is_ascii_digit())
                && height.chars().all(|c| c.is_ascii_digit()))
            .then(|| MediaSize::Dimensions(width.to_string(), height.to_string()))
        } else {
            token
                .chars()
                .all(|c| c.is_ascii_digit())
                .then(|| MediaSize::Width(token.to_string()))
        };

        if attributes.size.is_none() {
            attributes.size = size;
        }
    }

    attributes
}

/// A Subresource Integrity hash: `sha256-…`, `sha384-…` or `sha512-…`.
pub(crate) fn is_integrity(token: &str) -> bool {
    ["sha256-", "sha384-", "sha512-"]
        .iter()
        .find_map(|algorithm| token.strip_prefix(algorithm))
        .is_some_and(is_base64)
}

fn is_base64(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='))
}

impl MediaAttributes {
    fn size_attributes(&self) -> String {
        match &self.size {
            Some(MediaSize::Width(width)) if width.ends_with('%') => {
                format!(" style=\"width: {}\"", escape(width))
            }
            Some(MediaSize::Width(width)) => format!(" width=\"{}\"", escape(width)),
            Some(MediaSize::Dimensions(width, height)) => {
                format!(" width=\"{}\" height=\"{}\"", escape(width), escape(height))
            }
            None => String::new(),
        }
    }

    fn integrity_attribute(&self) -> String {
        if self.integrity.is_empty() {
            String::new()
        } else {
            format!(" integrity=\"{}\"", escape(&self.integrity.join(" ")))
        }
    }
}

/// Generate HTML for media element
///
/// # Arguments
///
/// * `url` - The media URL
/// * `alt` - Alt text (used for track label in video, ignored in audio)
/// * `title` - Optional title attribute
/// * `media_type` - The type of media
///
/// # Returns
///
/// HTML string for the media element
///
/// # Examples
///
/// ```
/// use umd::media::{generate_media_html, MediaType};
/// use umd::parser::Icons;
///
/// let html = generate_media_html("video.mp4", "Demo", Some("Product demo"), &MediaType::Video, &Icons::default());
/// assert!(html.contains("<video"));
/// assert!(html.contains("controls"));
/// ```
pub fn generate_media_html(
    url: &str,
    alt: &str,
    title: Option<&str>,
    media_type: &MediaType,
    icons: &crate::parser::Icons,
) -> String {
    generate_media_html_with_hint(url, alt, title, media_type, icons, false, None)
}

fn generate_media_html_with_hint(
    url: &str,
    alt: &str,
    title: Option<&str>,
    media_type: &MediaType,
    icons: &crate::parser::Icons,
    allow_fragment_extension_hint: bool,
    parameters: Option<&str>,
) -> String {
    let mime_type = get_mime_type_with_hint(url, media_type, allow_fragment_extension_hint);
    let media_attributes = parse_media_attributes(parameters);
    let title_attr = title
        .map(|t| format!(" title=\"{}\"", escape(t)))
        .unwrap_or_default();

    match media_type {
        MediaType::Video => {
            let track_label = escape(alt);
            let display_text = if alt.is_empty() { url } else { alt };
            format!(
                "<video controls{}>\n  <source src=\"{}\" type=\"{}\"{} />\n  <track kind=\"captions\" label=\"{}\" />\n  <a href=\"{}\" download class=\"download-link video-fallback\"{}>{} {}</a>\n</video>",
                format!("{}{}", title_attr, media_attributes.size_attributes()),
                escape(url),
                mime_type,
                media_attributes.integrity_attribute(),
                track_label,
                escape(url),
                media_attributes.integrity_attribute(),
                icons.video,
                escape(display_text)
            )
        }
        MediaType::Audio => {
            let display_text = if alt.is_empty() { url } else { alt };
            format!(
                "<audio controls{}>\n  <source src=\"{}\" type=\"{}\"{} />\n  <a href=\"{}\" download class=\"download-link audio-fallback\"{}>{} {}</a>\n</audio>",
                format!("{}{}", title_attr, media_attributes.size_attributes()),
                escape(url),
                mime_type,
                media_attributes.integrity_attribute(),
                escape(url),
                media_attributes.integrity_attribute(),
                icons.audio,
                escape(display_text)
            )
        }
        MediaType::Image => {
            let img_title = title
                .map(|t| format!(" title=\"{}\"", escape(t)))
                .unwrap_or_default();
            format!(
                "<picture{}>\n  <source srcset=\"{}\" type=\"{}\"{} />\n  <img src=\"{}\" alt=\"{}\" loading=\"lazy\"{} />\n</picture>",
                format!("{}{}", title_attr, media_attributes.size_attributes()),
                escape(url),
                mime_type,
                media_attributes.integrity_attribute(),
                escape(url),
                escape(alt),
                img_title
            )
        }
        MediaType::Downloadable => {
            let display_text = if alt.is_empty() { url } else { alt };
            format!(
                "<a href=\"{}\" download class=\"download-link\"{}{}{}>\n  {} {}\n</a>",
                escape(url),
                title_attr,
                media_attributes.size_attributes(),
                media_attributes.integrity_attribute(),
                icons.download,
                escape(display_text)
            )
        }
    }
}

/// Render `![alt](url "title"){parameters}`. A URL without a known extension
/// is an image.
pub(crate) fn render(
    url: &str,
    alt: &str,
    title: Option<&str>,
    parameters: Option<&str>,
    options: &crate::parser::ParserOptions,
) -> String {
    let hint = options.allow_fragment_extension_hint;
    if let Some(media_type) = detect_media_type_with_hint(url, hint) {
        return generate_media_html_with_hint(
            url,
            alt,
            title,
            &media_type,
            &options.icons,
            hint,
            parameters,
        );
    }
    let size = parse_media_attributes(parameters).size_attributes();
    let title = title.map_or_else(String::new, |t| format!(" title=\"{}\"", escape(t)));
    format!(
        "<picture{title}{size}>\n  <img src=\"{}\" alt=\"{}\" loading=\"lazy\"{title} />\n</picture>",
        escape(url),
        escape(alt)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_video() {
        assert_eq!(detect_media_type("video.mp4"), Some(MediaType::Video));
        assert_eq!(detect_media_type("video.webm"), Some(MediaType::Video));
        assert_eq!(detect_media_type("video.ogv"), Some(MediaType::Video));
        assert_eq!(detect_media_type("video.mov"), Some(MediaType::Video));
        assert_eq!(detect_media_type("VIDEO.MP4"), Some(MediaType::Video)); // Case insensitive
    }

    #[test]
    fn test_detect_audio() {
        assert_eq!(detect_media_type("audio.mp3"), Some(MediaType::Audio));
        assert_eq!(detect_media_type("audio.wav"), Some(MediaType::Audio));
        assert_eq!(detect_media_type("audio.ogg"), Some(MediaType::Audio));
        assert_eq!(detect_media_type("AUDIO.MP3"), Some(MediaType::Audio)); // Case insensitive
    }

    #[test]
    fn test_detect_image() {
        assert_eq!(detect_media_type("image.png"), Some(MediaType::Image));
        assert_eq!(detect_media_type("image.jpg"), Some(MediaType::Image));
        assert_eq!(detect_media_type("image.jpeg"), Some(MediaType::Image));
        assert_eq!(detect_media_type("image.gif"), Some(MediaType::Image));
        assert_eq!(detect_media_type("image.webp"), Some(MediaType::Image));
        assert_eq!(detect_media_type("image.avif"), Some(MediaType::Image));
        assert_eq!(detect_media_type("image.jxl"), Some(MediaType::Image)); // JPEG XL
    }

    #[test]
    fn test_detect_with_query_params() {
        assert_eq!(detect_media_type("video.mp4?v=123"), Some(MediaType::Video));
        assert_eq!(
            detect_media_type("image.png?size=large#anchor"),
            Some(MediaType::Image)
        );
    }

    #[test]
    fn test_detect_fragment_extension_hint_opt_in() {
        assert_eq!(
            detect_media_type_with_hint("/assets/image#.png", false),
            None
        );
        assert_eq!(
            detect_media_type_with_hint("/assets/image#.png", true),
            Some(MediaType::Image)
        );
    }

    #[test]
    fn test_detect_fragment_extension_hint_reject_non_extension() {
        assert_eq!(
            detect_media_type_with_hint("/assets/media#t=10", true),
            None
        );
        assert_eq!(
            detect_media_type_with_hint("/assets/image#section", true),
            None
        );
    }

    #[test]
    fn test_detect_fragment_extension_hint_tiff() {
        assert_eq!(
            detect_media_type_with_hint("/assets/photo#.tiff", true),
            Some(MediaType::Image)
        );
        assert_eq!(
            detect_media_type_with_hint("/assets/photo#.tif", true),
            Some(MediaType::Image)
        );
    }

    #[test]
    fn test_detect_downloadable_archives() {
        assert_eq!(detect_media_type("file.zip"), Some(MediaType::Downloadable));
        assert_eq!(detect_media_type("file.tar"), Some(MediaType::Downloadable));
        assert_eq!(detect_media_type("file.gz"), Some(MediaType::Downloadable));
        assert_eq!(detect_media_type("file.7z"), Some(MediaType::Downloadable));
        assert_eq!(detect_media_type("file.rar"), Some(MediaType::Downloadable));
    }

    #[test]
    fn test_detect_downloadable_documents() {
        assert_eq!(
            detect_media_type("document.pdf"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("document.doc"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("document.docx"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("spreadsheet.xls"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("spreadsheet.xlsx"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("presentation.ppt"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("presentation.pptx"),
            Some(MediaType::Downloadable)
        );
    }

    #[test]
    fn test_detect_downloadable_text() {
        assert_eq!(detect_media_type("file.txt"), Some(MediaType::Downloadable));
        assert_eq!(detect_media_type("data.csv"), Some(MediaType::Downloadable));
        assert_eq!(
            detect_media_type("config.json"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(detect_media_type("data.xml"), Some(MediaType::Downloadable));
        assert_eq!(
            detect_media_type("config.yaml"),
            Some(MediaType::Downloadable)
        );
    }

    #[test]
    fn test_detect_downloadable_executables() {
        assert_eq!(
            detect_media_type("installer.exe"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("installer.dmg"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("package.deb"),
            Some(MediaType::Downloadable)
        );
        assert_eq!(
            detect_media_type("package.rpm"),
            Some(MediaType::Downloadable)
        );
    }

    #[test]
    fn test_detect_unknown() {
        assert_eq!(detect_media_type("file.unknown"), None);
        assert_eq!(detect_media_type("noextension"), None);
    }

    #[test]
    fn test_generate_video_html() {
        let html = generate_media_html(
            "video.mp4",
            "Demo video",
            Some("Product demo"),
            &MediaType::Video,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains("<video controls"));
        assert!(html.contains("title=\"Product demo\""));
        assert!(html.contains("src=\"video.mp4\""));
        assert!(html.contains("type=\"video/mp4\""));
        assert!(html.contains("<track kind=\"captions\" label=\"Demo video\""));
        // Check for download fallback
        assert!(
            html.contains("<a href=\"video.mp4\" download class=\"download-link video-fallback\">")
        );
        assert!(html.contains(
            r#"<iconify-icon icon="ic:baseline-videocam" aria-hidden="true"></iconify-icon> Demo video"#
        ));
    }

    #[test]
    fn test_generate_audio_html() {
        let html = generate_media_html(
            "audio.mp3",
            "Background music",
            Some("Theme song"),
            &MediaType::Audio,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains("<audio controls"));
        assert!(html.contains("title=\"Theme song\""));
        assert!(html.contains("src=\"audio.mp3\""));
        assert!(html.contains("type=\"audio/mpeg\""));
        // Check for download fallback
        assert!(
            html.contains("<a href=\"audio.mp3\" download class=\"download-link audio-fallback\">")
        );
        assert!(html.contains(
            r#"<iconify-icon icon="ic:baseline-music-note" aria-hidden="true"></iconify-icon> Background music"#
        ));
    }

    #[test]
    fn test_generate_image_html() {
        let html = generate_media_html(
            "image.png",
            "Logo",
            Some("Company logo"),
            &MediaType::Image,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains("<picture"));
        assert!(html.contains("title=\"Company logo\""));
        assert!(html.contains("srcset=\"image.png\""));
        assert!(html.contains("type=\"image/png\""));
        assert!(html.contains("alt=\"Logo\""));
        assert!(html.contains("loading=\"lazy\""));
    }

    #[test]
    fn test_generate_without_title() {
        let html = generate_media_html(
            "video.mp4",
            "Video",
            None,
            &MediaType::Video,
            &crate::parser::Icons::default(),
        );
        assert!(!html.contains("title="));
        assert!(html.contains("<video controls>"));
    }

    #[test]
    fn test_html_escape() {
        let html = generate_media_html(
            "video.mp4?foo=bar&baz=qux",
            "Test <script>",
            Some("Title with \"quotes\""),
            &MediaType::Video,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains("&amp;"));
        assert!(html.contains("&lt;"));
        assert!(html.contains("&quot;"));
    }

    #[test]
    fn test_generate_downloadable_html() {
        let html = generate_media_html(
            "document.pdf",
            "Research Report",
            Some("Annual Research"),
            &MediaType::Downloadable,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains("<a href=\"document.pdf\" download class=\"download-link\""));
        assert!(html.contains("title=\"Annual Research\""));
        assert!(html.contains(
            r#"<iconify-icon icon="ic:baseline-file-download" aria-hidden="true"></iconify-icon> Research Report"#
        ));
    }

    #[test]
    fn test_downloadable_empty_alt() {
        let html = generate_media_html(
            "archive.zip",
            "",
            None,
            &MediaType::Downloadable,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains("<a href=\"archive.zip\" download"));
        assert!(html.contains(
            r#"<iconify-icon icon="ic:baseline-file-download" aria-hidden="true"></iconify-icon> archive.zip"#
        )); // URL as fallback
    }

    #[test]
    fn test_video_empty_alt_fallback() {
        let html = generate_media_html(
            "video.mp4",
            "",
            None,
            &MediaType::Video,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains(
            r#"<iconify-icon icon="ic:baseline-videocam" aria-hidden="true"></iconify-icon> video.mp4"#
        )); // URL as fallback in download link
    }

    #[test]
    fn test_audio_empty_alt_fallback() {
        let html = generate_media_html(
            "audio.mp3",
            "",
            None,
            &MediaType::Audio,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains(
            r#"<iconify-icon icon="ic:baseline-music-note" aria-hidden="true"></iconify-icon> audio.mp3"#
        )); // URL as fallback in download link
    }

    #[test]
    fn test_downloadable_with_query_params() {
        let html = generate_media_html(
            "document.pdf?version=2",
            "User Guide",
            None,
            &MediaType::Downloadable,
            &crate::parser::Icons::default(),
        );
        assert!(html.contains("href=\"document.pdf?version=2\""));
        assert!(html.contains(
            r#"<iconify-icon icon="ic:baseline-file-download" aria-hidden="true"></iconify-icon> User Guide"#
        ));
    }

    #[test]
    fn test_custom_icons() {
        let icons = crate::parser::Icons {
            video: r#"<i class="bi bi-camera-video"></i>"#.to_string(),
            audio: r#"<i class="bi bi-music-note"></i>"#.to_string(),
            download: r#"<i class="bi bi-file-earmark-arrow-down"></i>"#.to_string(),
            ..crate::parser::Icons::default()
        };
        let html = generate_media_html("video.mp4", "Demo", None, &MediaType::Video, &icons);
        assert!(html.contains(r#"<i class="bi bi-camera-video"></i>"#));
        assert!(!html.contains("bi-camera-video-fill"));

        let html = generate_media_html("doc.pdf", "Doc", None, &MediaType::Downloadable, &icons);
        assert!(html.contains(r#"<i class="bi bi-file-earmark-arrow-down"></i>"#));
        assert!(!html.contains("bi-file-earmark-arrow-down-fill"));
    }

    #[test]
    fn test_media_alone_in_a_paragraph_is_a_figure() {
        let html = crate::parse("![alt](image.png \"Title\")");
        assert!(html.contains(r#"<figure class="umd-block-justify">"#));
        assert!(html.contains("<picture"));
        let html = crate::parse("![a](a.png)\n![b](b.png)");
        assert_eq!(html.matches("<figure").count(), 1);
        assert_eq!(html.matches("<picture").count(), 2);
        let html = crate::parse("before ![alt](image.png) after");
        assert!(!html.contains("<figure"));
        assert!(html.contains("<picture"));
    }

    #[test]
    fn test_fragment_extension_hint_opt_in() {
        let options = crate::parser::ParserOptions {
            allow_fragment_extension_hint: true,
            ..Default::default()
        };
        let html = crate::parser::parse_to_html("![alt](/assets/image#.png)", &options);
        assert!(html.contains("type=\"image/png\""));
    }

    #[test]
    fn test_media_parameters() {
        let html = crate::parse("![Movie](movie.mp4){75%, sha256-abc123==, sha384-def456==}");
        assert!(html.contains(r#"<video controls style="width: 75%">"#));
        assert!(
            html.contains(r#"type="video/mp4" integrity="sha256-abc123== sha384-def456==" />"#)
        );
        assert!(html.contains(
            r#"class="download-link video-fallback" integrity="sha256-abc123== sha384-def456==""#
        ));
        assert!(!html.contains("{75%"));

        let html = crate::parse("![Photo](photo.png){320x240}");
        assert!(html.contains(r#"<picture width="320" height="240">"#));
        let html = crate::parse("![Manual](manual.pdf){sha512-ghi789==}");
        assert!(html.contains(
            r#"<a href="manual.pdf" download class="download-link" integrity="sha512-ghi789==">"#
        ));
    }

    #[test]
    fn test_media_parameters_ignore_invalid_and_duplicate_sizes() {
        let html = crate::parse("![Audio](audio.mp3){bad, 400, 800, sha256-not valid}");
        assert!(html.contains(r#"<audio controls width="400">"#));
        assert!(!html.contains("800"));
        assert!(!html.contains("integrity="));
        assert!(!html.contains("{bad"));
    }
}

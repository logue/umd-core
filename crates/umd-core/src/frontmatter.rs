//! Frontmatter extraction.
//!
//! Frontmatter is metadata at the very beginning of a document: YAML between
//! `---` lines, or TOML between `+++` lines.

/// Supported frontmatter formats
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontmatterFormat {
    /// YAML format (delimited by ---)
    Yaml,
    /// TOML format (delimited by +++)
    Toml,
}

/// Extracted frontmatter data
#[derive(Debug, Clone)]
pub struct Frontmatter {
    /// The format of the frontmatter
    pub format: FrontmatterFormat,
    /// The raw frontmatter content (without delimiters)
    pub content: String,
}

/// Split `input` into its frontmatter, if any, and the remaining document.
///
/// ```
/// use umd::frontmatter::extract_frontmatter;
///
/// let (frontmatter, content) = extract_frontmatter("---\ntitle: Hello\n---\n\n# Content");
/// assert_eq!(frontmatter.unwrap().content, "title: Hello");
/// assert_eq!(content, "\n# Content");
/// ```
pub fn extract_frontmatter(input: &str) -> (Option<Frontmatter>, String) {
    split(input).map_or_else(
        || (None, input.to_string()),
        |(frontmatter, rest)| (Some(frontmatter), rest.to_string()),
    )
}

fn split(input: &str) -> Option<(Frontmatter, &str)> {
    let (first, body) = input.split_once('\n')?;
    let delimiter = first.trim_end();
    let format = match delimiter {
        "---" => FrontmatterFormat::Yaml,
        "+++" => FrontmatterFormat::Toml,
        _ => return None,
    };
    let mut end = 0;
    for line in body.split_inclusive('\n') {
        if line.trim_end() == delimiter && end > 0 {
            let content = body[..end].trim_end_matches(['\n', '\r']).to_string();
            return Some((Frontmatter { format, content }, &body[end + line.len()..]));
        }
        end += line.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaml_and_toml() {
        let (fm, content) = extract_frontmatter("---\ntitle: T\ntags:\n  - a\n---\n\n# Content");
        let fm = fm.unwrap();
        assert_eq!(fm.format, FrontmatterFormat::Yaml);
        assert_eq!(fm.content, "title: T\ntags:\n  - a");
        assert_eq!(content, "\n# Content");

        let (fm, content) = extract_frontmatter("+++\ntitle = \"T\"\n+++\nx");
        assert_eq!(fm.unwrap().format, FrontmatterFormat::Toml);
        assert_eq!(content, "x");
    }

    #[test]
    fn must_be_closed_and_at_the_start() {
        for input in [
            "# Heading",
            "text\n---\na: b\n---\n",
            "---\nnever closed",
            "---",
        ] {
            let (fm, content) = extract_frontmatter(input);
            assert!(fm.is_none());
            assert_eq!(content, input);
        }
    }
}

//! HTML output.

use std::collections::HashMap;

use crate::html::{escape, escape_into, escape_text};
use crate::parser::ParserOptions;
use crate::standard;
use crate::syntax::block::{self, Block, Document, Item, Task};
use crate::syntax::inline::{self, Inline};
use crate::syntax::source;
use crate::syntax::table::{Cell, Table};
use crate::{code, media, url};

/// Prefix of ids written by the author, so they cannot clash with the page.
const ID_PREFIX: &str = "h-";

/// Render a document to its body and its footnote section.
pub(crate) fn document(input: &str, options: &ParserOptions) -> (String, Option<String>) {
    let source = source::clean(input, options.allow_bidi_in_code_blocks);
    let source = source::remove_comments(&source);
    let (document, blocks) = block::parse(&source, options);
    let mut renderer = Renderer {
        document: &document,
        out: String::with_capacity(source.len() * 2),
        depth: 0,
        headings: 0,
        notes: Vec::new(),
        note_index: HashMap::new(),
    };
    renderer.blocks(&blocks);
    let body = std::mem::take(&mut renderer.out);
    let footnotes = renderer.footnotes();
    (body.trim_end().to_string(), footnotes)
}

struct Renderer<'a> {
    document: &'a Document,
    out: String,
    /// Standard plugins around the current position.
    depth: usize,
    headings: usize,
    /// Referenced footnotes in order of appearance, with reference counts.
    notes: Vec<(String, usize)>,
    note_index: HashMap<String, usize>,
}

impl Renderer<'_> {
    fn blocks(&mut self, blocks: &[Block]) {
        for block in blocks {
            self.block(block, None);
        }
    }

    /// Render `block`, with the classes of a placement line in front of it.
    fn block(&mut self, block: &Block, placement: Option<crate::decoration::Placement>) {
        let class = placement.map_or("", |p| p.block_class());
        match block {
            Block::Placed(placement, block) => return self.block(block, Some(*placement)),
            Block::Paragraph { text, style } => {
                let nodes = inline::parse(text, self.document, self.depth);
                let only_media = nodes.iter().any(|n| matches!(n, Inline::Media { .. }))
                    && nodes.iter().all(|node| match node {
                        Inline::Media { .. } | Inline::SoftBreak | Inline::HardBreak => true,
                        Inline::Text(text) => text.trim().is_empty(),
                        _ => false,
                    });
                match nodes.as_slice() {
                    _ if only_media && style.is_empty() => {
                        let class = placement.map_or("umd-block-justify", |p| p.media_class());
                        self.out += &format!("<figure class=\"{class}\">\n");
                        self.inlines(&nodes);
                        self.out += "\n</figure>";
                    }
                    [Inline::Template(_)] if style.is_empty() && placement.is_none() => {
                        self.inlines(&nodes);
                    }
                    _ => {
                        let attributes = match placement {
                            Some(p) => format!(" class=\"{}\"", p.text_class()),
                            None => style.attributes(),
                        };
                        self.out += &format!("<p{attributes}>");
                        self.inlines(&nodes);
                        self.out += "</p>";
                    }
                }
            }
            Block::Code { info, text } => self.out += &code::block(info, text, class),
            Block::Table(table) => self.table(table, class),
            Block::Template {
                name,
                args,
                content,
            } => {
                let classes = format!("umd-block-plugin{}{class}", separator(class));
                self.out += &standard::template(&classes, name, args, content);
            }
            _ if placement.is_some() => {
                self.out += &format!("<div class=\"{class}\">\n");
                self.block(block, None);
                self.out += "</div>";
            }

            Block::Heading { level, text, id } => {
                self.headings += 1;
                let id = match id {
                    Some(id) => format!("{ID_PREFIX}{id}"),
                    None => format!("h{level}-{}", self.headings),
                };
                self.out += &format!("<h{level} id=\"{id}\">");
                self.inline(text);
                self.out += &format!("</h{level}>");
            }
            Block::Rule => self.out += "<hr />",
            Block::Quote(blocks) => {
                self.out += "<blockquote class=\"umd-blockquote\">\n";
                self.blocks(blocks);
                self.out += "</blockquote>";
            }
            Block::Note { kind, blocks } => self.note(kind, blocks),
            Block::List {
                start,
                loose,
                items,
            } => {
                let (open, close) = match start {
                    None => ("<ul>".to_string(), "</ul>"),
                    Some(1) => ("<ol>".to_string(), "</ol>"),
                    Some(start) => (format!("<ol start=\"{start}\">"), "</ol>"),
                };
                self.out += &open;
                self.out.push('\n');
                for item in items {
                    self.item(item, *loose);
                }
                self.out += close;
            }
            Block::Definitions(items) => {
                self.out += "<dl>";
                for (term, definition) in items {
                    self.out += "<dt>";
                    self.inline(term);
                    self.out += "</dt><dd>";
                    self.inline(definition);
                    self.out += "</dd>";
                }
                self.out += "</dl>";
            }
            Block::Detail {
                summary,
                open,
                blocks,
            } => {
                self.out += if *open { "<details open>" } else { "<details>" };
                if let Some(summary) = summary {
                    self.out += &format!("<summary>{}</summary>", escape_text(summary));
                }
                self.out.push('\n');
                self.nested(blocks);
                self.out += "</details>";
            }
            Block::Popover { trigger, blocks } => {
                let (button, id) = standard::popover_button(trigger);
                self.out += &format!("{button}<div id=\"{id}\" popover>\n");
                self.nested(blocks);
                self.out += "</div>";
            }
            Block::Math(formula) => self.out += &standard::math(formula, true),
            Block::Clear => self.out += "<div class=\"clearfix\"></div>",
            Block::TooDeep(source) => {
                self.out += "<p>";
                self.too_deep(source);
                self.out += "</p>";
            }
        }
        self.out.push('\n');
    }

    fn nested(&mut self, blocks: &[Block]) {
        self.depth += 1;
        self.blocks(blocks);
        self.depth -= 1;
    }

    fn too_deep(&mut self, source: &str) {
        self.out += "<span class=\"umd-error-deep-recursive\">";
        self.out += &escape_text(source);
        self.out += "</span>";
    }

    fn item(&mut self, item: &Item, loose: bool) {
        self.out += "<li>";
        if let Some(task) = item.task {
            self.out += match task {
                Task::Open => "<input type=\"checkbox\" disabled=\"\" /> ",
                Task::Done => "<input type=\"checkbox\" checked=\"\" disabled=\"\" /> ",
                Task::Indeterminate => {
                    "<input type=\"checkbox\" disabled=\"\" data-task=\"indeterminate\" aria-checked=\"mixed\" /> "
                }
            };
        }
        for (i, block) in item.blocks.iter().enumerate() {
            match block {
                Block::Paragraph { text, style } if !loose && style.is_empty() => {
                    if i > 0 {
                        self.newline();
                    }
                    self.inline(text);
                }
                _ => {
                    self.newline();
                    self.block(block, None);
                }
            }
        }
        self.out += "</li>\n";
    }

    fn newline(&mut self) {
        if !self.out.ends_with('\n') {
            self.out.push('\n');
        }
    }

    fn note(&mut self, kind: &str, blocks: &[Block]) {
        let icons = &self.document.options.icons;
        // Only types with a DPUB-ARIA counterpart get a role.
        let (label, role, icon) = match kind {
            "tip" => ("Tip", " role=\"doc-tip note\"", &icons.tip),
            "important" => ("Important", "", &icons.important),
            "warning" => ("Warning", "", &icons.warning),
            "caution" => ("Caution", "", &icons.caution),
            "must" => ("Must", "", &icons.must),
            "recommend" => ("Recommend", "", &icons.recommend),
            "dont" => ("Don't", "", &icons.dont),
            "never" => ("Never", "", &icons.never),
            "example" => ("Example", " role=\"doc-example region\"", &icons.example),
            _ => ("Note", " role=\"doc-notice note\"", &icons.note),
        };
        self.out += &format!(
            "<aside class=\"umd-note umd-note-{kind}\"{role}><p class=\"umd-note-title\">{icon} {label}</p>\n"
        );
        self.blocks(blocks);
        self.out += "</aside>";
    }

    fn table(&mut self, table: &Table, class: &str) {
        let base = if table.umd {
            "umd-table"
        } else {
            "umd-list-table"
        };
        self.out += &format!("<table class=\"{base}{}{class}\">", separator(class));
        let (head, body) = table.rows.split_at(usize::from(table.head));
        for (tag, rows) in [("thead", head), ("tbody", body)] {
            if rows.is_empty() {
                continue;
            }
            self.out += &format!("<{tag}>");
            for row in rows {
                self.out += "<tr>";
                row.iter().for_each(|cell| self.cell(cell));
                self.out += "</tr>";
            }
            self.out += &format!("</{tag}>");
        }
        self.out += "</table>";
    }

    fn cell(&mut self, cell: &Cell) {
        let tag = if cell.header { "th" } else { "td" };
        self.out += &format!("<{tag}{}", cell.style.attributes());
        if let Some(align) = cell.align {
            self.out += &format!(" align=\"{align}\"");
        }
        if cell.colspan > 1 {
            self.out += &format!(" colspan=\"{}\"", cell.colspan);
        }
        if cell.rowspan > 1 {
            self.out += &format!(" rowspan=\"{}\"", cell.rowspan);
        }
        self.out.push('>');
        self.inline(&cell.text);
        self.out += &format!("</{tag}>");
    }

    // --- Inline ------------------------------------------------------------

    fn inline(&mut self, text: &str) {
        let nodes = inline::parse(text, self.document, self.depth);
        self.inlines(&nodes);
    }

    fn inlines(&mut self, nodes: &[Inline]) {
        for node in nodes {
            match node {
                Inline::Text(text) => escape_into(text, &mut self.out),
                Inline::SoftBreak => self.out.push('\n'),
                Inline::HardBreak => self.out += "<br />\n",
                Inline::Code(text) => {
                    self.out += &code::inline(text, &self.document.options.icons.color_swatch);
                }
                Inline::Html(html) | Inline::Template(html) => self.out += html,
                Inline::Element {
                    open,
                    close,
                    children,
                    ..
                } => {
                    self.out += open;
                    self.inlines(children);
                    self.out += close;
                }
                Inline::Abbr {
                    text, description, ..
                } => {
                    self.out += &format!(
                        "<abbr title=\"{}\">{}</abbr>",
                        escape(&inline::plain_text(description)),
                        escape_text(text)
                    );
                }
                Inline::Link {
                    url,
                    title,
                    attributes,
                    children,
                } => self.link(url, title.as_deref(), attributes, children),
                Inline::Media {
                    url,
                    alt,
                    title,
                    parameters,
                } => {
                    self.out += &media::render(
                        url,
                        alt,
                        title.as_deref(),
                        parameters.as_deref(),
                        &self.document.options,
                    );
                }
                Inline::Footnote(label) => self.footnote_reference(label),
                Inline::TooDeep(source) => self.too_deep(source),
            }
        }
    }

    fn link(&mut self, url: &str, title: Option<&str>, attributes: &str, children: &[Inline]) {
        self.out += "<a href=\"";
        match url.strip_prefix('#') {
            // The author writes the id without the prefix it is given.
            Some(id) if self.document.has_heading(id) => {
                self.out += &format!("#{ID_PREFIX}{id}");
            }
            _ => escape_into(url, &mut self.out),
        }
        self.out.push('"');
        if let Some(title) = title {
            self.out += &format!(" title=\"{}\"", escape(title));
        }
        const WARNING: &str = "umd-idn-warning-link";
        if !url::is_idn(url) {
            self.out += attributes;
        } else if attributes.contains(" class=\"") {
            let merged = format!(" class=\"{WARNING} ");
            self.out += &attributes.replacen(" class=\"", &merged, 1);
        } else {
            self.out += &format!("{attributes} class=\"{WARNING}\"");
        }
        self.out.push('>');
        self.inlines(children);
        self.out += "</a>";
    }

    // --- Footnotes -----------------------------------------------------------

    fn footnote_reference(&mut self, label: &str) {
        let index = *self.note_index.entry(label.to_string()).or_insert_with(|| {
            self.notes.push((label.to_string(), 0));
            self.notes.len() - 1
        });
        let count = &mut self.notes[index].1;
        *count += 1;
        let suffix = match *count {
            1 => String::new(),
            count => format!("-{count}"),
        };
        let label = escape(label);
        self.out += &format!(
            "<sup class=\"footnote-ref\"><a href=\"#fn-{label}\" id=\"fnref-{label}{suffix}\" data-footnote-ref>{}</a></sup>",
            index + 1
        );
    }

    fn footnotes(mut self) -> Option<String> {
        // Footnotes may refer to further footnotes, so `notes` can grow.
        let mut bodies = Vec::new();
        while bodies.len() < self.notes.len() {
            let blocks = self.document.footnotes.get(&self.notes[bodies.len()].0);
            self.blocks(blocks.map_or(&[], Vec::as_slice));
            bodies.push(std::mem::take(&mut self.out));
        }
        if bodies.is_empty() {
            return None;
        }
        let mut out = String::from("<section class=\"footnotes\" data-footnotes>\n<ol>\n");
        for (i, (body, (label, count))) in bodies.iter().zip(&self.notes).enumerate() {
            let label = escape(label);
            let mut back = String::new();
            for n in 1..=*count {
                let (suffix, mark) = match n {
                    1 => (String::new(), String::new()),
                    n => (
                        format!("-{n}"),
                        format!("<sup class=\"footnote-ref\">{n}</sup>"),
                    ),
                };
                let number = format!("{}{suffix}", i + 1);
                back += &format!(
                    " <a href=\"#fnref-{label}{suffix}\" class=\"footnote-backref\" data-footnote-backref data-footnote-backref-idx=\"{number}\" aria-label=\"Back to reference {number}\">↩{mark}</a>"
                );
            }
            out += &format!("<li id=\"fn-{label}\">\n");
            match body.trim_end().strip_suffix("</p>") {
                Some(text) => out += &format!("{text}{back}</p>\n"),
                None => out += &format!("{body}<p>{}</p>\n", back.trim_start()),
            }
            out += "</li>\n";
        }
        out += "</ol>\n</section>";
        Some(out)
    }
}

/// Space between a fixed class and an optional one.
fn separator(class: &str) -> &'static str {
    if class.is_empty() { "" } else { " " }
}

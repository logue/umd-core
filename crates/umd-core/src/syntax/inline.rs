//! Inline parser.
//!
//! One pass pairs brackets and code spans, then the text is parsed by
//! ranges, so an unclosed bracket never causes a second search.

use std::collections::HashMap;
use std::ops::Range;

use super::args::{Args, name_len, quoted_end, unquote};
use super::block::Document;
use crate::html::escape_text;
use crate::standard::{self, Form};
use crate::url;

/// Nesting of plugins and links that is parsed at all, whatever the options
/// say. It bounds the stack on hostile input.
const MAX_RECURSION: usize = 48;
/// Shorthand delimiters that can be open at the same time in one scope.
const MAX_OPEN: usize = 32;
/// Nesting depth used when the host sets no limit.
pub(crate) const MAX_DEPTH: usize = 64;

#[derive(Debug)]
pub(crate) enum Inline {
    Text(String),
    SoftBreak,
    HardBreak,
    Code(String),
    /// Finished HTML.
    Html(String),
    /// A standard plugin, written as a plugin or as its Markdown shorthand.
    Element {
        open: String,
        close: String,
        children: Vec<Inline>,
        source: Range<usize>,
    },
    /// `<abbr>`, whose description is rendered as an attribute.
    Abbr {
        text: String,
        description: Vec<Inline>,
        source: Range<usize>,
    },
    /// A plugin for the host.
    Template(String),
    Link {
        url: String,
        title: Option<String>,
        attributes: String,
        children: Vec<Inline>,
    },
    Media {
        url: String,
        alt: String,
        title: Option<String>,
        parameters: Option<String>,
    },
    Footnote(String),
    /// Source of a call nested deeper than the limit.
    TooDeep(String),
}

/// Parse `source`. `depth` is the number of standard plugins around it.
pub(crate) fn parse(source: &str, document: &Document, depth: usize) -> Vec<Inline> {
    let parser = Parser {
        source,
        document,
        pairs: Pairs::new(source),
    };
    let mut nodes = parser.range(0..source.len(), 0, false);
    limit_depth(&mut nodes, source, depth, document.max_depth());
    nodes
}

/// Replace calls beyond the nesting limit with their source.
fn limit_depth(nodes: &mut [Inline], source: &str, depth: usize, max: usize) {
    for node in nodes {
        match node {
            Inline::Element {
                source: span,
                children,
                ..
            }
            | Inline::Abbr {
                source: span,
                description: children,
                ..
            } => {
                if depth >= max {
                    *node = Inline::TooDeep(source[span.clone()].to_string());
                } else {
                    limit_depth(children, source, depth + 1, max);
                }
            }
            Inline::Link { children, .. } => limit_depth(children, source, depth, max),
            _ => {}
        }
    }
}

/// The text of `nodes` without markup, for attributes.
pub(crate) fn plain_text(nodes: &[Inline]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            Inline::Text(text) | Inline::Code(text) | Inline::TooDeep(text) => out += text,
            Inline::SoftBreak | Inline::HardBreak => out.push(' '),
            Inline::Element { children, .. } | Inline::Link { children, .. } => {
                out += &plain_text(children);
            }
            Inline::Abbr { text, .. } => out += text,
            Inline::Media { alt, .. } => out += alt,
            Inline::Html(_) | Inline::Template(_) | Inline::Footnote(_) => {}
        }
    }
    out
}

/// Opening offset to closing offset, for brackets and code spans.
struct Pairs {
    brackets: HashMap<usize, usize>,
    code: HashMap<usize, usize>,
}

impl Pairs {
    fn new(source: &str) -> Self {
        let bytes = source.as_bytes();
        let code = code_spans(bytes);
        let mut brackets = HashMap::new();
        let mut open: [Vec<usize>; 3] = Default::default();
        let mut i = 0;
        while i < bytes.len() {
            let kind = match bytes[i] {
                b'(' | b')' => 0,
                b'{' | b'}' => 1,
                _ => 2,
            };
            match bytes[i] {
                b'\\' => i += 1,
                b'`' => {
                    i = code.get(&i).copied().unwrap_or_else(|| run_end(bytes, i)) - 1;
                }
                b'"' => {
                    if let Some(&paren) = open[0].last()
                        && let Some(end) =
                            quoted_end(source, i).or_else(|| title_end(bytes, paren, i))
                    {
                        i = end;
                    }
                }
                b'(' | b'{' | b'[' => open[kind].push(i),
                b')' | b'}' | b']' => {
                    brackets.extend(open[kind].pop().map(|start| (start, i)));
                }
                _ => {}
            }
            i += 1;
        }
        Pairs { brackets, code }
    }
}

/// `bytes[quote]` starts the title of the link whose `(` is at `paren`.
fn title_end(bytes: &[u8], paren: usize, quote: usize) -> Option<usize> {
    if paren == 0 || bytes[paren - 1] != b']' || !bytes[quote - 1].is_ascii_whitespace() {
        return None;
    }
    let mut i = quote + 1;
    while *bytes.get(i)? != b'"' {
        i += if bytes[i] == b'\\' { 2 } else { 1 };
    }
    let after = bytes[i + 1..].iter().find(|b| !b.is_ascii_whitespace());
    (after == Some(&b')')).then_some(i)
}

fn run_end(bytes: &[u8], start: usize) -> usize {
    let marker = bytes[start];
    start + bytes[start..].iter().take_while(|b| **b == marker).count()
}

/// Every possible code span: start of a backtick run to the end of the next
/// run of the same length.
fn code_spans(bytes: &[u8]) -> HashMap<usize, usize> {
    let mut runs = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let end = run_end(bytes, i);
            runs.push((i, end));
            i = end;
        } else {
            i += 1;
        }
    }
    let mut next: HashMap<usize, usize> = HashMap::new();
    let mut spans = HashMap::new();
    for (start, end) in runs.into_iter().rev() {
        if let Some(close) = next.insert(end - start, end) {
            spans.insert(start, close);
        }
    }
    spans
}

/// An open shorthand delimiter. Its marker is kept as a text node at `node`,
/// so it needs no cleanup when it is never closed.
struct Opener {
    marker: u8,
    len: usize,
    node: usize,
    start: usize,
}

struct Parser<'a> {
    source: &'a str,
    document: &'a Document,
    pairs: Pairs,
}

/// Nodes and open delimiters of one range. Delimiters do not pair across the
/// border of a plugin or link.
#[derive(Default)]
struct Scope {
    nodes: Vec<Inline>,
    openers: Vec<Opener>,
}

impl Scope {
    fn text(&mut self, text: &str) {
        // A node after an opener must stay separate from the opener's marker.
        let sealed = self
            .openers
            .last()
            .is_some_and(|o| o.node + 1 == self.nodes.len());
        match self.nodes.last_mut() {
            Some(Inline::Text(last)) if !sealed => last.push_str(text),
            _ => self.nodes.push(Inline::Text(text.to_string())),
        }
    }

    /// Index of the opener that a closing run of `left` markers pairs with.
    fn find_opener(&mut self, marker: u8, left: usize, combines: bool) -> Option<usize> {
        let of_len = |len| {
            self.openers
                .iter()
                .rposition(|o| o.marker == marker && o.len == len)
        };
        if !combines {
            return of_len(left);
        }
        let last = self.openers.iter().rposition(|o| o.marker == marker)?;
        match left {
            1 => {
                let single = of_len(1)?;
                let (outer, inner) = (&self.openers[single], &self.openers[last]);
                // `***a* b**`: both openers come from one run, so their order
                // is free. Put the one that closes first inside.
                if inner.node == outer.node + 1 && inner.start == outer.start + 1 {
                    let (node, start) = (outer.node, outer.start);
                    self.nodes.swap(node, node + 1);
                    self.openers[single].len = 2;
                    self.openers[last].len = 1;
                    self.openers[last].start = start + 2;
                    return Some(last);
                }
                Some(single)
            }
            2 => of_len(2).or(Some(last)),
            _ => Some(last),
        }
    }
}

impl Parser<'_> {
    fn bracket(&self, open: usize, end: usize) -> Option<usize> {
        self.pairs
            .brackets
            .get(&open)
            .copied()
            .filter(|close| *close < end)
    }

    /// `range` without surrounding whitespace.
    fn trim(&self, range: Range<usize>) -> Range<usize> {
        let text = &self.source[range.clone()];
        let start = range.start + text.len() - text.trim_start().len();
        start..start + text.trim().len()
    }

    fn range(&self, range: Range<usize>, level: usize, in_link: bool) -> Vec<Inline> {
        let bytes = &self.source.as_bytes()[..range.end];
        let mut scope = Scope::default();
        let (mut i, mut copied) = (range.start, range.start);
        while i < range.end {
            let flush = |scope: &mut Scope| {
                if copied < i {
                    scope.text(&self.source[copied..i]);
                }
            };
            let next = match bytes[i] {
                b'\\' => {
                    let next = bytes.get(i + 1);
                    if next == Some(&b'\n') {
                        flush(&mut scope);
                        scope.nodes.push(Inline::HardBreak);
                        Some(i + 2)
                    } else if next.is_some_and(u8::is_ascii_punctuation) {
                        flush(&mut scope);
                        scope.text(&self.source[i + 1..i + 2]);
                        Some(i + 2)
                    } else {
                        None
                    }
                }
                b'\n' => {
                    let line = &self.source[copied..i];
                    let text = line.trim_end_matches([' ', '\t']);
                    if !text.is_empty() {
                        scope.text(text);
                    }
                    scope.nodes.push(if line.ends_with("  ") {
                        Inline::HardBreak
                    } else {
                        Inline::SoftBreak
                    });
                    let rest = &self.source[i + 1..range.end];
                    Some(range.end - rest.trim_start_matches([' ', '\t']).len())
                }
                b'`' => {
                    let run = run_end(bytes, i);
                    match self.pairs.code.get(&i).filter(|end| **end <= range.end) {
                        Some(&end) => {
                            flush(&mut scope);
                            let text = self.source[run..end - (run - i)].replace('\n', " ");
                            let inner = text
                                .strip_prefix(' ')
                                .and_then(|t| t.strip_suffix(' '))
                                .filter(|t| !t.trim().is_empty());
                            scope
                                .nodes
                                .push(Inline::Code(inner.unwrap_or(&text).to_string()));
                            Some(end)
                        }
                        None => {
                            i = run;
                            continue;
                        }
                    }
                }
                b'*' | b'_' | b'~' | b'%' | b'|' | b'\'' => {
                    let end = run_end(bytes, i);
                    let in_word = bytes[i] == b'_'
                        && i > range.start
                        && bytes[i - 1].is_ascii_alphanumeric()
                        && bytes.get(end).is_some_and(u8::is_ascii_alphanumeric);
                    if end - i > 1 || bytes[i] == b'*' || (bytes[i] == b'_' && !in_word) {
                        flush(&mut scope);
                        self.delimiter(&mut scope, i..end, &range);
                        Some(end)
                    } else {
                        None
                    }
                }
                b'&' => self
                    .plugin(i, range.end, level, in_link)
                    .or_else(|| self.entity(i, range.end))
                    .map(|(nodes, end)| {
                        flush(&mut scope);
                        for node in nodes {
                            match node {
                                Inline::Text(text) => scope.text(&text),
                                node => scope.nodes.push(node),
                            }
                        }
                        end
                    }),
                b'!' if bytes.get(i + 1) == Some(&b'[') => {
                    self.media(i + 1, range.end, level).map(|(node, end)| {
                        flush(&mut scope);
                        scope.nodes.push(node);
                        end
                    })
                }
                b'[' | b'<' | b'h' | b'w' | b'@' if !in_link => {
                    let found = match bytes[i] {
                        b'[' => self.link(i, range.end, level).map(|(n, end)| (i, n, end)),
                        b'<' => self.autolink(i, range.end).map(|(n, end)| (i, n, end)),
                        b'@' => self.email(copied, i, range.end),
                        _ => self
                            .bare_url(range.start, i, range.end)
                            .map(|(n, end)| (i, n, end)),
                    };
                    found.map(|(start, node, end)| {
                        if copied < start {
                            scope.text(&self.source[copied..start]);
                        }
                        scope.nodes.push(node);
                        end
                    })
                }
                _ => None,
            };
            match next {
                Some(end) => {
                    i = end;
                    copied = end;
                }
                None => i += 1,
            }
        }
        if copied < range.end {
            scope.text(&self.source[copied..range.end]);
        }
        scope.nodes
    }

    // --- Shorthand -------------------------------------------------------

    fn delimiter(&self, scope: &mut Scope, run: Range<usize>, range: &Range<usize>) {
        let marker = self.source.as_bytes()[run.start];
        let before = self.source[range.start..run.start].chars().next_back();
        let after = self.source[run.end..range.end].chars().next();
        let is_text = |c: Option<char>| c.is_some_and(|c| !c.is_whitespace());
        let is_word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        // `||` and `%%` come from notations that allow inner spaces.
        let loose = matches!(marker, b'|' | b'%');
        let mut can_open = is_text(after) || (loose && after.is_some());
        let mut can_close = is_text(before) || (loose && before.is_some());
        if marker == b'_' && run.len() == 1 {
            // snake_case is a word.
            can_open &= !is_word(before);
            can_close &= !is_word(after);
        }

        let mut at = run.start;
        let combines = matches!(marker, b'*' | b'_');
        if !combines && standard::shorthand(marker, run.len()).is_none() {
            return scope.text(&self.source[run]);
        }
        while can_close && at < run.end {
            let left = run.end - at;
            let Some(index) = scope.find_opener(marker, left, combines) else {
                break;
            };
            let opener = &scope.openers[index];
            let (len, node, start) = (opener.len, opener.node, opener.start);
            scope.openers.truncate(index);
            let children = scope.nodes.split_off(node + 1);
            scope.nodes.pop();
            at += len;
            self.element(scope, marker, len, children, start..at);
        }
        if !can_open {
            if at < run.end {
                scope.text(&self.source[at..run.end]);
            }
            return;
        }
        while at < run.end {
            let left = run.end - at;
            let len = if combines { 2 - left % 2 } else { left };
            if scope.openers.len() == MAX_OPEN {
                scope.openers.remove(0);
            }
            scope.openers.push(Opener {
                marker,
                len,
                node: scope.nodes.len(),
                start: at,
            });
            scope
                .nodes
                .push(Inline::Text(self.source[at..at + len].to_string()));
            at += len;
        }
    }

    /// The single place where Markdown notation becomes a plugin call.
    fn element(
        &self,
        scope: &mut Scope,
        marker: u8,
        len: usize,
        children: Vec<Inline>,
        source: Range<usize>,
    ) {
        let form = standard::shorthand(marker, len)
            .and_then(|name| standard::inline(name, &Args::default(), &self.document.options));
        match form {
            Some(Form::Wrap { open, close }) => scope.nodes.push(Inline::Element {
                open,
                close,
                children,
                source,
            }),
            _ => scope.nodes.extend(children),
        }
    }

    // --- Plugins ---------------------------------------------------------

    fn plugin(
        &self,
        start: usize,
        end: usize,
        level: usize,
        in_link: bool,
    ) -> Option<(Vec<Inline>, usize)> {
        let source = self.source;
        let bytes = source.as_bytes();
        let name_end = start + 1 + name_len(&source[start + 1..end]);
        let name = &source[start + 1..name_end];
        if name.is_empty() {
            return None;
        }
        let mut at = name_end;
        let mut raw_args = None;
        if bytes.get(at) == Some(&b'(') {
            let close = self.bracket(at, end)?;
            raw_args = Some(&source[at + 1..close]);
            at = close + 1;
        }
        let mut content = None;
        if at < end && bytes[at] == b'{' {
            let close = self.bracket(at, end)?;
            content = Some(self.trim(at + 1..close));
            at = close + 1;
        }
        if at >= end || bytes[at] != b';' {
            return None;
        }
        let call_end = at + 1;
        if raw_args.is_none()
            && content.is_none()
            && self.entity(start, end).is_some_and(|(_, e)| e == call_end)
        {
            return None;
        }

        let raw = raw_args.unwrap_or("");
        let mut args = Args::parse(raw);
        // `&name(x);` is `&name(){x};`, except that `x` is not markup.
        let mut literal = None;
        if content.is_none() && args.positional > 0 {
            let single = args.single().map(str::to_string);
            let known = standard::inline(name, &args, &self.document.options).is_some();
            if single.is_some() || known {
                literal = Some(single.unwrap_or_else(|| raw.trim().to_string()));
                args = Args::default();
            }
        }

        let Some(form) = standard::inline(name, &args, &self.document.options) else {
            let content = match (&literal, &content) {
                (Some(text), _) => text,
                (None, Some(range)) => &source[range.clone()],
                (None, None) => "",
            };
            let html = standard::template("umd-plugin-inline", name, &args, content);
            return Some((vec![Inline::Template(html)], call_end));
        };
        if let Form::Math = form {
            let formula = match &content {
                Some(range) if !range.is_empty() => source[range.clone()].to_string(),
                _ => unquote(raw.trim()).unwrap_or_else(|| raw.to_string()),
            };
            return Some((
                vec![Inline::Html(standard::math(&formula, false))],
                call_end,
            ));
        }
        if level >= MAX_RECURSION {
            let text = source[start..call_end].to_string();
            return Some((vec![Inline::TooDeep(text)], call_end));
        }
        let children = match (literal, content) {
            (Some(text), _) => vec![Inline::Text(text)],
            (None, Some(range)) => self.range(range, level + 1, in_link),
            (None, None) => Vec::new(),
        };
        let nodes = match form {
            Form::Wrap { open, close } => vec![Inline::Element {
                open,
                close,
                children,
                source: start..call_end,
            }],
            Form::Abbr { text } => vec![Inline::Abbr {
                text,
                description: children,
                source: start..call_end,
            }],
            Form::Void(html) => vec![Inline::Html(html.to_string())],
            Form::Unwrap | Form::Math => children,
        };
        Some((nodes, call_end))
    }

    fn entity(&self, start: usize, end: usize) -> Option<(Vec<Inline>, usize)> {
        let text = &self.source[start..end];
        let len = text
            .bytes()
            .take(40)
            .position(|b| b == b';')
            .filter(|len| *len > 1)?;
        let body = &text[1..len];
        if !body.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'#') {
            return None;
        }
        let entity = &text[..=len];
        let decoded = html_escape::decode_html_entities(entity);
        if decoded == entity {
            return None;
        }
        // An entity is not a way around the forbidden characters.
        let decoded = crate::sanitizer::sanitize(&decoded).into_owned();
        Some((vec![Inline::Text(decoded)], start + len + 1))
    }

    // --- Links and media ---------------------------------------------------

    /// Destination, title and end of `(…)` or `[label]` after a link text
    /// that closes at `close`.
    fn target(
        &self,
        open: usize,
        close: usize,
        end: usize,
    ) -> Option<(String, Option<String>, usize)> {
        let bytes = self.source.as_bytes();
        if close + 1 < end
            && bytes[close + 1] == b'('
            && let Some(paren) = self.bracket(close + 1, end)
        {
            let (destination, title) = url::split_title(&self.source[close + 2..paren]);
            let url = url::resolve(destination, &self.document.options)?;
            return Some((url, title, paren + 1));
        }
        let mut label = &self.source[open + 1..close];
        let mut after = close + 1;
        if after < end
            && bytes[after] == b'['
            && let Some(label_close) = self.bracket(after, end)
        {
            if label_close > after + 1 {
                label = &self.source[after + 1..label_close];
            }
            after = label_close + 1;
        }
        let (url, title) = self.document.reference(label)?;
        Some((url.clone(), title.clone(), after))
    }

    /// Contents and end of a `{…}` directly at `at`.
    fn attributes(&self, at: usize, end: usize) -> Option<(&str, usize)> {
        if at >= end || self.source.as_bytes()[at] != b'{' {
            return None;
        }
        let close = self.bracket(at, end)?;
        let inner = &self.source[at + 1..close];
        (!inner.contains('\n')).then_some((inner, close + 1))
    }

    fn link(&self, open: usize, end: usize, level: usize) -> Option<(Inline, usize)> {
        let close = self.bracket(open, end)?;
        if let Some(label) = self.source[open + 1..close].strip_prefix('^') {
            return self
                .document
                .has_footnote(label)
                .then(|| (Inline::Footnote(label.to_string()), close + 1));
        }
        if level >= MAX_RECURSION {
            return None;
        }
        let (url, title, mut after) = self.target(open, close, end)?;
        let mut attributes = String::new();
        if let Some((spec, spec_end)) = self.attributes(after, end)
            && let Some(parsed) = link_attributes(spec)
        {
            attributes = parsed;
            after = spec_end;
        }
        let children = self.range(open + 1..close, level + 1, true);
        Some((
            Inline::Link {
                url,
                title,
                attributes,
                children,
            },
            after,
        ))
    }

    fn media(&self, open: usize, end: usize, level: usize) -> Option<(Inline, usize)> {
        if level >= MAX_RECURSION {
            return None;
        }
        let close = self.bracket(open, end)?;
        let (url, title, mut after) = self.target(open, close, end)?;
        let mut parameters = None;
        if let Some((spec, spec_end)) = self.attributes(after, end) {
            parameters = Some(spec.to_string());
            after = spec_end;
        }
        let alt = plain_text(&self.range(open + 1..close, level + 1, true));
        Some((
            Inline::Media {
                url,
                alt,
                title,
                parameters,
            },
            after,
        ))
    }

    fn autolink(&self, start: usize, end: usize) -> Option<(Inline, usize)> {
        let text = &self.source[start + 1..end];
        let len = text.find(|c: char| c == '>' || c == '<' || c.is_whitespace())?;
        if text.as_bytes()[len] != b'>' {
            return None;
        }
        let text = &text[..len];
        let after = start + len + 2;
        if is_email(text) {
            return Some((simple_link(format!("mailto:{text}"), text), after));
        }
        crate::sanitizer::scheme(text).filter(|scheme| scheme.len() > 1)?;
        let url = url::resolve(text, &self.document.options)?;
        Some((simple_link(url, text), after))
    }

    fn bare_url(&self, range_start: usize, start: usize, end: usize) -> Option<(Inline, usize)> {
        if !self.document.options.gfm_extensions {
            return None;
        }
        let text = &self.source[start..end];
        let prefix = if text.starts_with("www.") {
            "http://"
        } else if text.starts_with("http://") || text.starts_with("https://") {
            ""
        } else {
            return None;
        };
        let previous = self.source[range_start..start].chars().next_back();
        if previous.is_some_and(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        let len = text
            .find(|c: char| {
                c.is_whitespace()
                    || matches!(
                        c,
                        '<' | '`'
                            | '、'
                            | '。'
                            | '，'
                            | '．'
                            | '「'
                            | '」'
                            | '『'
                            | '』'
                            | '（'
                            | '）'
                            | '【'
                            | '】'
                    )
            })
            .unwrap_or(text.len());
        let mut text = &text[..len];
        let mut excess = text.matches(')').count() as isize - text.matches('(').count() as isize;
        while let Some(last) = text.chars().next_back() {
            match last {
                ')' if excess > 0 => excess -= 1,
                '?' | '!' | '.' | ',' | ':' | ';' | '*' | '_' | '~' | '\'' | '"' | '|' | '%' => {}
                _ => break,
            }
            text = &text[..text.len() - 1];
        }
        let host = text.split_once("://").map_or(text, |(_, host)| host);
        if !host.starts_with(char::is_alphanumeric) || (!prefix.is_empty() && text.len() < 5) {
            return None;
        }
        let url = url::resolve(&format!("{prefix}{text}"), &self.document.options)?;
        Some((simple_link(url, text), start + text.len()))
    }

    /// An address around the `@` at `at`; its local part is in the text that
    /// starts at `from`.
    fn email(&self, from: usize, at: usize, end: usize) -> Option<(usize, Inline, usize)> {
        if !self.document.options.gfm_extensions {
            return None;
        }
        let is_local = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+');
        let is_domain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
        let start = at - (at - from - self.source[from..at].trim_end_matches(is_local).len());
        let rest = &self.source[at + 1..end];
        let domain = &rest[..rest.find(|c| !is_domain(c)).unwrap_or(rest.len())];
        let domain = domain.trim_end_matches(['.', '-']);
        let address = &self.source[start..at + 1 + domain.len()];
        is_email(address).then(|| {
            let link = simple_link(format!("mailto:{address}"), address);
            (start, link, at + 1 + domain.len())
        })
    }
}

fn simple_link(url: String, text: &str) -> Inline {
    Inline::Link {
        url,
        title: None,
        attributes: String::new(),
        children: vec![Inline::Text(text.to_string())],
    }
}

fn is_email(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_`{|}~-".contains(&b))
        && domain.contains('.')
        && domain.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

/// `{#id .class sha256-…}` after a link. `None` when nothing in it is valid.
fn link_attributes(spec: &str) -> Option<String> {
    let is_name = |t: &str| {
        !t.is_empty()
            && t.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    };
    let (mut id, mut classes, mut integrity) = (None, Vec::new(), Vec::new());
    for token in spec.split([' ', '\t', ',']).filter(|t| !t.is_empty()) {
        if crate::media::is_integrity(token) {
            integrity.push(token);
        } else if let Some(name) = token.strip_prefix('#') {
            id = Some(name).filter(|n| is_name(n)).or(id);
        } else if let Some(name) = token.strip_prefix('.') {
            classes.extend(Some(name).filter(|n| is_name(n)));
        } else if is_name(token) {
            if id.is_none() {
                id = Some(token);
            } else {
                classes.push(token);
            }
        }
    }
    let mut out = String::new();
    if let Some(id) = id {
        out += &format!(" id=\"{id}\"");
    }
    if !classes.is_empty() {
        out += &format!(" class=\"{}\"", classes.join(" "));
    }
    if !integrity.is_empty() {
        out += &format!(" integrity=\"{}\"", escape_text(&integrity.join(" ")));
    }
    (!out.is_empty()).then_some(out)
}

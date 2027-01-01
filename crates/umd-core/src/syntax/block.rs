//! Block parser.
//!
//! Indentation never decides where a plugin's box ends; `{{` and `}}` do.
//! For the same reason an indented line is not a code block. Indentation only
//! tells what belongs to a list item.

use std::collections::{HashMap, HashSet};

use super::args::{Args, args_end, name_len, unquote};
use super::inline::MAX_DEPTH;
use super::scan::{Marker, Scan, dedent, fence_open, indent_width, is_blank, skip_indent};
use super::table::{self, Table};
use crate::decoration::{self, Placement, Style};
use crate::parser::ParserOptions;
use crate::standard::{self, BlockForm};
use crate::url;

/// Longest label in bytes. Without a limit, nested brackets cost quadratic time.
const MAX_LABEL: usize = 999;

/// Nesting of containers (quotes, lists, boxes) that is parsed at all.
const MAX_CONTAINERS: usize = 32;

#[derive(Debug)]
pub(crate) enum Block {
    Paragraph {
        text: String,
        style: Style,
    },
    Heading {
        level: usize,
        text: String,
        id: Option<String>,
    },
    Rule,
    Code {
        info: String,
        text: String,
    },
    Quote(Vec<Block>),
    /// `> [!NOTE]`
    Note {
        kind: String,
        blocks: Vec<Block>,
    },
    List {
        start: Option<u32>,
        loose: bool,
        items: Vec<Item>,
    },
    Table(Table),
    Definitions(Vec<(String, String)>),
    /// A plugin for the host.
    Template {
        name: String,
        args: Args,
        content: String,
    },
    Detail {
        summary: Option<String>,
        open: bool,
        blocks: Vec<Block>,
    },
    Popover {
        trigger: String,
        blocks: Vec<Block>,
    },
    Math(String),
    Clear,
    /// Source of a call nested deeper than the limit.
    TooDeep(String),
    /// A block after a `CENTER:` line.
    Placed(Placement, Box<Block>),
}

#[derive(Debug)]
pub(crate) struct Item {
    pub task: Option<Task>,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Task {
    Open,
    Done,
    Indeterminate,
}

/// What the whole document shares: options and definitions.
pub(crate) struct Document {
    pub options: ParserOptions,
    references: HashMap<String, (String, Option<String>)>,
    pub footnotes: HashMap<String, Vec<Block>>,
    /// Heading ids written by the author, without prefix, as written and
    /// percent-encoded.
    heading_ids: HashSet<String>,
}

fn normalize_label(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

impl Document {
    pub fn reference(&self, label: &str) -> Option<&(String, Option<String>)> {
        if self.references.is_empty() || label.len() > MAX_LABEL {
            return None;
        }
        self.references.get(&normalize_label(label))
    }

    pub fn has_footnote(&self, label: &str) -> bool {
        label.len() <= MAX_LABEL && self.footnotes.contains_key(label)
    }

    /// Whether the fragment `id` names an author's heading.
    pub fn has_heading(&self, id: &str) -> bool {
        self.heading_ids.contains(id)
    }

    pub fn max_depth(&self) -> usize {
        match self.options.max_inline_nesting {
            None | Some(0) => MAX_DEPTH,
            Some(max) => MAX_DEPTH.min(max.into()),
        }
    }
}

pub(crate) fn parse(source: &str, options: &ParserOptions) -> (Document, Vec<Block>) {
    let mut parser = Parser {
        document: Document {
            options: options.clone(),
            references: HashMap::new(),
            footnotes: HashMap::new(),
            heading_ids: HashSet::new(),
        },
    };
    let lines: Vec<&str> = source.lines().collect();
    let blocks = parser.container(&lines, Context::default());
    (parser.document, blocks)
}

#[derive(Debug, Clone, Copy, Default)]
struct Context {
    /// Containers around this one.
    containers: usize,
    /// Standard plugins around this one.
    plugins: usize,
    /// Inside a `:::` block, where `:::name` is text.
    in_colons: bool,
}

/// An established block plugin call.
struct Call<'a> {
    name: &'a str,
    raw_args: &'a str,
    content: Option<Vec<&'a str>>,
    colons: bool,
    /// Last line of the call.
    end: usize,
}

/// `@name(args)` or `:::name args` at the start of `text`.
fn colon_head(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix(":::")?;
    let (name, args) = rest.split_at(name_len(rest));
    let separated = args.is_empty() || args.starts_with([' ', '\t']);
    (!name.is_empty() && separated).then(|| (name, args.trim()))
}

/// Parse the plugin call that starts in line `index` at byte `offset`. `None`
/// when there is none or it is incomplete; the line is then ordinary text.
fn call<'a>(
    lines: &[&'a str],
    scan: &Scan,
    index: usize,
    offset: usize,
    in_colons: bool,
) -> Option<Call<'a>> {
    let line = lines[index];
    let text = skip_indent(&line[offset..]);
    let start = line.len() - text.len();
    if !in_colons && let Some((name, raw_args)) = colon_head(text) {
        let end = scan.colon_close(index)?;
        return Some(Call {
            name,
            raw_args,
            content: Some(lines[index + 1..end].to_vec()),
            colons: true,
            end,
        });
    }

    let name_start = start + 1;
    let name_end = name_start + name_len(text.strip_prefix('@')?);
    if name_end == name_start || line.as_bytes().get(name_end) != Some(&b'(') {
        return None;
    }
    let close = args_end(line, name_end)?;
    let mut call = Call {
        name: &line[name_start..name_end],
        raw_args: &line[name_end + 1..close],
        content: None,
        colons: false,
        end: index,
    };
    let rest = skip_indent(&line[close + 1..]);
    let at = line.len() - rest.len();
    if rest.starts_with("{{") {
        let (end, closer) = *scan.boxes.get(&(index, at))?;
        // Text after the closing braces is not allowed.
        if !is_blank(&lines[end][closer + 2..]) {
            return None;
        }
        call.content = Some(if end == index {
            vec![&line[at + 2..closer]]
        } else {
            let mut content = vec![&line[at + 2..]];
            content.extend(&lines[index + 1..end]);
            content.push(&lines[end][..closer]);
            content
        });
        call.end = end;
    } else if let Some(content) = rest.strip_prefix('{') {
        call.content = Some(vec![content.trim_end().strip_suffix('}')?]);
    } else if !is_blank(rest) {
        return None;
    }
    Some(call)
}

fn heading(text: &str) -> Option<(usize, &str)> {
    let level = text.bytes().take_while(|b| *b == b'#').count();
    let rest = &text[level..];
    if !(1..=6).contains(&level) || !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    let rest = rest.trim();
    let open = rest.trim_end_matches('#');
    let closed = open.is_empty() || open.ends_with([' ', '\t']);
    Some((level, if closed { open.trim_end() } else { rest }))
}

/// Split off `{#id}` at the end of a heading. The last one wins.
fn heading_id(text: &str) -> (&str, Option<String>) {
    let split = || {
        let (before, id) = text.trim_end().strip_suffix('}')?.rsplit_once("{#")?;
        let valid = !id.is_empty()
            && id
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_');
        valid.then(|| (before.trim_end(), Some(id.to_string())))
    };
    split().unwrap_or((text, None))
}

fn is_rule(text: &str) -> bool {
    let text = text.trim_end();
    let Some(marker @ (b'-' | b'*' | b'_')) = text.as_bytes().first().copied() else {
        return false;
    };
    text.bytes().filter(|b| *b == marker).count() >= 3
        && text.bytes().all(|b| b == marker || b == b' ' || b == b'\t')
}

fn underline(text: &str) -> Option<usize> {
    let text = text.trim_end();
    let marker = *text.as_bytes().first()?;
    let level = match marker {
        b'=' => 1,
        b'-' => 2,
        _ => return None,
    };
    (text.len() >= 2 && text.bytes().all(|b| b == marker)).then_some(level)
}

/// `:term|definition`
fn definition(text: &str) -> Option<(&str, &str)> {
    let (term, definition) = text.strip_prefix(':')?.split_once('|')?;
    (!term.starts_with(':') && !term.trim().is_empty()).then(|| (term.trim(), definition.trim()))
}

/// `[label]: rest`
fn labelled(text: &str) -> Option<(&str, &str)> {
    let (label, rest) = text.strip_prefix('[')?.split_once("]:")?;
    (!label.trim().is_empty() && !label.contains(['[', ']'])).then_some((label, rest.trim()))
}

const NOTES: [(&str, &str); 14] = [
    ("NOTE", "note"),
    ("SUCCESS", "note"),
    ("TIP", "tip"),
    ("INFO", "tip"),
    ("IMPORTANT", "important"),
    ("WARNING", "warning"),
    ("WARN", "warning"),
    ("CAUTION", "caution"),
    ("DANGER", "caution"),
    ("MUST", "must"),
    ("RECOMMEND", "recommend"),
    ("DONT", "dont"),
    ("NEVER", "never"),
    ("EXAMPLE", "example"),
];

fn note(line: &str) -> Option<(&'static str, &str)> {
    let (name, rest) = line.trim_start().strip_prefix("[!")?.split_once(']')?;
    let (_, kind) = NOTES.iter().find(|(alias, _)| *alias == name)?;
    Some((kind, rest))
}

/// Blocks of one container under construction.
#[derive(Default)]
struct Output<'a> {
    blocks: Vec<Block>,
    paragraph: Vec<&'a str>,
    /// A placement line waits for the block it applies to.
    placement: Option<Placement>,
}

impl Output<'_> {
    fn push(&mut self, block: Block) {
        self.flush();
        self.push_now(block);
    }

    fn push_now(&mut self, block: Block) {
        self.blocks.push(match self.placement.take() {
            Some(placement) => Block::Placed(placement, Box::new(block)),
            None => block,
        });
    }

    fn flush(&mut self) {
        if !self.paragraph.is_empty() {
            let text = std::mem::take(&mut self.paragraph).join("\n");
            self.push_now(Block::Paragraph {
                text: text.trim_end().to_string(),
                style: Style::default(),
            });
        }
    }
}

struct Parser {
    document: Document,
}

impl Parser {
    fn container(&mut self, lines: &[&str], context: Context) -> Vec<Block> {
        let mut out = Output::default();
        if context.containers >= MAX_CONTAINERS {
            out.paragraph = lines.iter().map(|line| line.trim_start()).collect();
            out.flush();
            return out.blocks;
        }
        let scan = Scan::new(lines);
        let mut i = 0;
        while i < lines.len() {
            i = self.block(lines, &scan, i, context, &mut out);
        }
        out.flush();
        out.blocks
    }

    /// Parse what starts at line `i`; return the line after it.
    fn block<'a>(
        &mut self,
        lines: &[&'a str],
        scan: &Scan,
        i: usize,
        context: Context,
        out: &mut Output<'a>,
    ) -> usize {
        let line = lines[i];
        let text = skip_indent(line);
        let inner = Context {
            containers: context.containers + 1,
            ..context
        };
        if is_blank(line) {
            out.flush();
            return i + 1;
        }

        if let (Some((_, _, info)), Some(&(end, closed))) = (fence_open(text), scan.fences.get(&i))
        {
            let indent = indent_width(line);
            let last = if closed { end } else { end + 1 };
            let mut code = String::new();
            for line in &lines[i + 1..last] {
                code += dedent(line, indent);
                code.push('\n');
            }
            out.push(Block::Code {
                info: info.to_string(),
                text: code,
            });
            return end + 1;
        }

        if text.starts_with('>') {
            let end = quote_end(lines, scan, i, context.in_colons);
            let mut quoted: Vec<&str> = lines[i..end]
                .iter()
                .map(|line| {
                    let text = skip_indent(line);
                    text.strip_prefix('>')
                        .map_or(text, |rest| rest.strip_prefix(' ').unwrap_or(rest))
                })
                .collect();
            let block = match note(quoted[0]) {
                Some((kind, rest)) => {
                    quoted[0] = rest;
                    Block::Note {
                        kind: kind.to_string(),
                        blocks: self.container(&quoted, inner),
                    }
                }
                None => Block::Quote(self.container(&quoted, inner)),
            };
            out.push(block);
            return end;
        }

        if let Some(call) = call(lines, scan, i, 0, context.in_colons) {
            let end = call.end;
            let source = || lines[i..=end].join("\n");
            out.flush();
            for block in self.plugin(call, inner, source) {
                out.push_now(block);
            }
            return end + 1;
        }

        if !out.paragraph.is_empty()
            && let Some(level) = underline(text)
        {
            let heading = std::mem::take(&mut out.paragraph).join("\n");
            let heading = self.heading(level, heading.trim_end());
            out.push_now(heading);
            return i + 1;
        }
        if is_rule(text) {
            out.push(Block::Rule);
            return i + 1;
        }
        if let Some((level, text)) = heading(text) {
            let heading = self.heading(level, text);
            out.push(heading);
            return i + 1;
        }

        if let Some(marker) = Marker::parse(line)
            && (out.paragraph.is_empty() || interrupts(&marker, line))
        {
            let (list, end) = self.list(lines, scan, i, marker, inner);
            out.push(list);
            return end;
        }

        if let Some(end) = self.table_end(lines, scan, i) {
            out.push(Block::Table(table::parse(
                &lines[i..end],
                &self.document.options,
            )));
            return end;
        }

        if definition(text).is_some() {
            let items: Vec<_> = lines[i..]
                .iter()
                .map_while(|line| definition(skip_indent(line)))
                .map(|(term, text)| (term.to_string(), text.to_string()))
                .collect();
            let end = i + items.len();
            out.push(Block::Definitions(items));
            return end;
        }

        if out.paragraph.is_empty()
            && let Some((label, rest)) = labelled(text)
            && let Some(end) = self.define(lines, scan, i, label, rest, inner)
        {
            return end;
        }

        if let Some(placement) = decoration::placement(text)
            && lines[i + 1..].iter().any(|line| !is_blank(line))
        {
            out.flush();
            out.placement = Some(placement);
            return i + 1;
        }
        if let Some((style, rest)) = decoration::strip_prefixes(text, &self.document.options)
            && !rest.is_empty()
        {
            out.push(Block::Paragraph {
                text: rest.trim_end().to_string(),
                style,
            });
            return i + 1;
        }

        out.paragraph.push(text);
        i + 1
    }

    fn heading(&mut self, level: usize, text: &str) -> Block {
        let (text, id) = heading_id(text);
        if let Some(id) = &id {
            self.document
                .heading_ids
                .extend([id.clone(), url::encode(id)]);
        }
        Block::Heading {
            level,
            text: text.to_string(),
            id,
        }
    }

    fn table_end(&self, lines: &[&str], scan: &Scan, i: usize) -> Option<usize> {
        let gfm = self.document.options.gfm_extensions;
        let count = |f: fn(&str) -> bool| {
            i + (i..lines.len())
                .take_while(|&n| !scan.code[n] && f(lines[n]))
                .count()
        };
        if table::is_row(lines[i]) {
            return Some(count(table::is_row));
        }
        // GFM tables may omit the outer pipes.
        let has_separator = lines.get(i + 1).is_some_and(|l| table::is_separator(l));
        (gfm && lines[i].contains('|') && has_separator)
            .then(|| count(|line| line.contains('|') && !skip_indent(line).starts_with('>')))
    }

    /// Footnote and link reference definitions. Returns the line after it.
    fn define(
        &mut self,
        lines: &[&str],
        scan: &Scan,
        i: usize,
        label: &str,
        rest: &str,
        context: Context,
    ) -> Option<usize> {
        if let Some(label) = label.strip_prefix('^') {
            if !self.document.options.gfm_extensions
                || label.is_empty()
                || label.contains(char::is_whitespace)
            {
                return None;
            }
            let mut body = vec![rest];
            let mut end = i + 1;
            for (n, line) in lines.iter().enumerate().skip(i + 1) {
                let continues = indent_width(line) >= 2
                    || (!is_blank(line)
                        && !is_blank(lines[n - 1])
                        && labelled(line).is_none()
                        && !starts_block(lines, scan, n, 0, context.in_colons));
                if continues {
                    body.extend(&lines[end..n]);
                    body.push(dedent(line, 4));
                    end = n + 1;
                } else if !is_blank(line) {
                    break;
                }
            }
            let blocks = self.container(&body, context);
            self.document
                .footnotes
                .entry(label.to_string())
                .or_insert(blocks);
            return Some(end);
        }
        let (destination, title) = url::split_title(rest);
        if destination.is_empty() || destination.contains(char::is_whitespace) {
            return None;
        }
        let url = url::resolve(destination, &self.document.options)?;
        self.document
            .references
            .entry(normalize_label(label))
            .or_insert((url, title));
        Some(i + 1)
    }

    fn plugin(
        &mut self,
        call: Call,
        mut context: Context,
        source: impl Fn() -> String,
    ) -> Vec<Block> {
        let args = Args::parse(call.raw_args);
        let raw_content = || {
            let text = call.content.as_deref().unwrap_or_default().join("\n");
            // Keep the indentation of the first line if it has its own line.
            let text = text.trim_end();
            match text.split_once('\n') {
                Some((first, rest)) if is_blank(first) => rest.trim_start_matches('\n').to_string(),
                _ if call.colons => text.to_string(),
                _ => text.trim_start().to_string(),
            }
        };
        let Some(form) = standard::block(call.name, &args) else {
            return vec![Block::Template {
                name: call.name.to_string(),
                args,
                content: raw_content(),
            }];
        };
        match form {
            BlockForm::Clear => return vec![Block::Clear],
            BlockForm::Math => {
                let mut formula = raw_content();
                if formula.trim().is_empty() {
                    let raw = call.raw_args.trim();
                    formula = unquote(raw).unwrap_or_else(|| raw.to_string());
                }
                return vec![Block::Math(formula)];
            }
            _ => {}
        }
        context.in_colons |= call.colons;
        let wraps = !matches!(form, BlockForm::Unwrap);
        if wraps && context.plugins >= self.document.max_depth() {
            return vec![Block::TooDeep(source())];
        }
        context.plugins += usize::from(wraps);
        let blocks = self.container(call.content.as_deref().unwrap_or_default(), context);
        match form {
            BlockForm::Detail { summary, open } => vec![Block::Detail {
                summary,
                open,
                blocks,
            }],
            BlockForm::Popover { trigger } => vec![Block::Popover { trigger, blocks }],
            _ => blocks,
        }
    }

    fn list(
        &mut self,
        lines: &[&str],
        scan: &Scan,
        start: usize,
        first: Marker,
        context: Context,
    ) -> (Block, usize) {
        let mut items = Vec::new();
        let mut loose = false;
        let mut i = start;
        let mut marker = first;
        loop {
            let (body, end, inner_blank) = item_lines(lines, scan, i, &marker, context.in_colons);
            loose |= inner_blank;
            items.push(self.item(body, context));
            i = end;
            // The next item may follow blank lines.
            let next = (i..lines.len()).find(|&n| !is_blank(lines[n]));
            let sibling = next.and_then(|n| {
                let marker = Marker::parse(lines[n])?;
                let same = marker.kind == first.kind
                    && marker.number.is_some() == first.number.is_some()
                    && !is_rule(skip_indent(lines[n]));
                same.then_some((n, marker))
            });
            match sibling {
                Some((n, next)) => {
                    loose |= n > i;
                    i = n;
                    marker = next;
                }
                None => break,
            }
        }
        let list = Block::List {
            start: first.number,
            loose,
            items,
        };
        (list, i)
    }

    fn item(&mut self, mut body: Vec<&str>, context: Context) -> Item {
        let mut task = None;
        if self.document.options.gfm_extensions {
            let text = skip_indent(body[0]);
            for (marker, state) in [
                ("[ ]", Task::Open),
                ("[x]", Task::Done),
                ("[X]", Task::Done),
                ("[-]", Task::Indeterminate),
            ] {
                if let Some(rest) = text.strip_prefix(marker)
                    && rest.starts_with([' ', '\t'])
                {
                    task = Some(state);
                    body[0] = rest;
                }
            }
        }
        Item {
            task,
            blocks: self.container(&body, context),
        }
    }
}

/// Whether a list may start right after paragraph text.
fn interrupts(marker: &Marker, line: &str) -> bool {
    !is_blank(&line[marker.offset..]) && matches!(marker.number, None | Some(1))
}

/// Last line of the code block or plugin call that starts at line `i`.
fn construct_end(lines: &[&str], scan: &Scan, i: usize, offset: usize, in_colons: bool) -> usize {
    if let Some((end, _)) = scan.fences.get(&i) {
        return *end;
    }
    call(lines, scan, i, offset, in_colons).map_or(i, |call| call.end)
}

/// Whether line `i` is something other than paragraph text.
fn starts_block(lines: &[&str], scan: &Scan, i: usize, offset: usize, in_colons: bool) -> bool {
    let line = &lines[i][offset..];
    let text = skip_indent(line);
    scan.code[i]
        || text.starts_with('>')
        || table::is_row(text)
        || heading(text).is_some()
        || is_rule(text)
        || Marker::parse(line).is_some_and(|marker| interrupts(&marker, line))
        || definition(text).is_some()
        || decoration::placement(text).is_some()
        || call(lines, scan, i, offset, in_colons).is_some()
}

/// Whether an unindented line `i` still belongs to the list item before it.
fn attaches_to_item(lines: &[&str], scan: &Scan, i: usize, in_colons: bool) -> bool {
    let text = skip_indent(lines[i]);
    scan.fences.contains_key(&i)
        || text.starts_with('>')
        || table::is_row(text)
        || call(lines, scan, i, 0, in_colons).is_some()
        || (decoration::placement(text).is_some()
            && i + 1 < lines.len()
            && decoration::placement(lines[i + 1]).is_none()
            && attaches_to_item(lines, scan, i + 1, in_colons))
}

/// The line after the quote that starts at line `i`.
fn quote_end(lines: &[&str], scan: &Scan, start: usize, in_colons: bool) -> usize {
    let mut in_paragraph = false;
    for i in start..lines.len() {
        let text = skip_indent(lines[i]);
        if let Some(rest) = text.strip_prefix('>') {
            let offset = lines[i].len() - rest.len();
            in_paragraph = !is_blank(rest) && !starts_block(lines, scan, i, offset, in_colons);
        } else if !in_paragraph || is_blank(text) || starts_block(lines, scan, i, 0, in_colons) {
            return i;
        }
    }
    lines.len()
}

/// Lines of the list item at line `start` relative to its content column, the
/// line after it, and whether a blank line separates its own blocks.
fn item_lines<'a>(
    lines: &[&'a str],
    scan: &Scan,
    start: usize,
    marker: &Marker,
    in_colons: bool,
) -> (Vec<&'a str>, usize, bool) {
    let mut body = vec![&lines[start][marker.offset..]];
    let mut end = construct_end(lines, scan, start, marker.offset, in_colons) + 1;
    body.extend(
        lines[start + 1..end]
            .iter()
            .map(|line| dedent(line, marker.column)),
    );
    let mut in_paragraph =
        !is_blank(body[0]) && !starts_block(lines, scan, start, marker.offset, in_colons);
    let (mut loose, mut nested) = (false, false);
    let mut i = end;
    while i < lines.len() {
        let line = lines[i];
        if is_blank(line) {
            i += 1;
            continue;
        }
        let after_blank = i > end;
        let child = Marker::parse(line).filter(|_| !is_rule(skip_indent(line)));
        let inside = match child {
            Some(child) => child.indent >= marker.column.min(marker.indent + 2),
            None => indent_width(line) > marker.indent,
        };
        if !inside {
            let attached = !after_blank
                && child.is_none()
                && (attaches_to_item(lines, scan, i, in_colons)
                    || (in_paragraph && !starts_block(lines, scan, i, 0, in_colons)));
            if !attached {
                break;
            }
        }
        // A blank line between nested items does not loosen this list.
        loose |= after_blank && !nested;
        nested |= child.is_some();
        body.extend(std::iter::repeat_n("", i - end));
        end = construct_end(lines, scan, i, 0, in_colons) + 1;
        body.extend(lines[i..end].iter().map(|line| dedent(line, marker.column)));
        in_paragraph = match child {
            Some(child) => !is_blank(&line[child.offset..]),
            None => end == i + 1 && !starts_block(lines, scan, i, 0, in_colons),
        };
        i = end;
    }
    (body, end, loose)
}

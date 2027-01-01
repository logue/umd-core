//! Lookup tables computed once per container.
//!
//! Every "where does this end?" question is answered by one pass over the
//! lines, so unclosed openers cost nothing extra and parsing stays linear.

use std::collections::HashMap;

use super::args::{args_end, name_len};

/// `(line index, byte offset)`
pub(crate) type Pos = (usize, usize);

pub(crate) fn skip_indent(line: &str) -> &str {
    let indent = line.bytes().take_while(|b| matches!(b, b' ' | b'\t'));
    &line[indent.count()..]
}

pub(crate) fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// An opening code fence: marker character, marker length, info string.
pub(crate) fn fence_open(text: &str) -> Option<(u8, usize, &str)> {
    let marker = *text.as_bytes().first()?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let len = text.bytes().take_while(|b| *b == marker).count();
    let info = text[len..].trim();
    (len >= 3 && !(marker == b'`' && info.contains('`'))).then_some((marker, len, info))
}

/// Follows code fences line by line, looking through quote and list markers.
#[derive(Default)]
pub(crate) struct FenceTracker {
    open: Option<(u8, usize, bool)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FenceLine {
    Outside,
    Open,
    Inside,
    Close,
}

impl FenceTracker {
    pub fn step(&mut self, line: &str) -> FenceLine {
        if let Some((marker, len, quoted)) = self.open {
            let mut text = skip_indent(line);
            if quoted && !text.starts_with('>') {
                self.open = None; // the quote ended, and the fence with it
            } else {
                while quoted && text.starts_with('>') {
                    text = skip_indent(&text[1..]);
                }
                let run = text.bytes().take_while(|b| *b == marker).count();
                if run >= len && is_blank(&text[run..]) {
                    self.open = None;
                    return FenceLine::Close;
                }
                return FenceLine::Inside;
            }
        }
        let (mut text, mut quoted) = (skip_indent(line), false);
        loop {
            if let Some(rest) = text.strip_prefix('>') {
                quoted = true;
                text = skip_indent(rest);
            } else if let Some(marker) = Marker::parse(text) {
                text = skip_indent(&text[marker.offset..]);
            } else {
                break;
            }
        }
        match fence_open(text) {
            Some((marker, len, _)) => {
                self.open = Some((marker, len, quoted));
                FenceLine::Open
            }
            None => FenceLine::Outside,
        }
    }
}

/// A list marker.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Marker {
    /// Column of the marker.
    pub indent: usize,
    /// Column of the item's content.
    pub column: usize,
    /// Byte offset of the item's content.
    pub offset: usize,
    /// `-`, `+`, `*`, or the delimiter of an ordered list.
    pub kind: u8,
    /// Start number of an ordered list.
    pub number: Option<u32>,
}

impl Marker {
    pub fn parse(line: &str) -> Option<Self> {
        let indent = indent_width(line);
        let text = skip_indent(line);
        let start = line.len() - text.len();
        let digits = text.bytes().take_while(u8::is_ascii_digit).count();
        let kind = *text.as_bytes().get(digits)?;
        let number = match (digits, kind) {
            (0, b'-' | b'+' | b'*') => None,
            (1..=9, b'.' | b')') => Some(text[..digits].parse().ok()?),
            _ => return None,
        };
        let width = digits + 1;
        let rest = &text[width..];
        let gap = rest.len() - skip_indent(rest).len();
        if gap == 0 && !rest.is_empty() {
            return None;
        }
        let gap = if is_blank(rest) || gap > 4 {
            gap.min(1)
        } else {
            gap
        };
        Some(Marker {
            indent,
            column: indent + width + gap.max(1),
            offset: start + width + gap,
            kind,
            number,
        })
    }
}

/// Width of the leading whitespace, counting a tab as four columns.
pub(crate) fn indent_width(line: &str) -> usize {
    line.bytes()
        .map_while(|b| match b {
            b' ' => Some(1),
            b'\t' => Some(4),
            _ => None,
        })
        .sum()
}

/// Remove up to `columns` columns of leading whitespace.
pub(crate) fn dedent(line: &str, columns: usize) -> &str {
    let mut removed = 0;
    for (i, b) in line.bytes().enumerate() {
        if removed >= columns || (b != b' ' && b != b'\t') {
            return &line[i..];
        }
        removed += if b == b'\t' { 4 } else { 1 };
    }
    ""
}

/// Tables for the lines of one container.
pub(crate) struct Scan {
    /// For a line that opens a code fence: its last line, and whether that
    /// line is the closing fence.
    pub fences: HashMap<usize, (usize, bool)>,
    /// The line belongs to a code block.
    pub code: Vec<bool>,
    /// Position of each `{{` to the position of its `}}`.
    pub boxes: HashMap<Pos, Pos>,
    /// The next bare `:::` line at or after each line.
    bare_colons: Vec<Option<usize>>,
}

impl Scan {
    pub fn new(lines: &[&str]) -> Self {
        let mut scan = Scan {
            fences: HashMap::new(),
            code: vec![false; lines.len()],
            boxes: HashMap::new(),
            bare_colons: vec![None; lines.len() + 1],
        };
        let mut tracker = FenceTracker::default();
        let mut braces = Braces::default();
        let mut fence = None;
        for (i, line) in lines.iter().enumerate() {
            let state = tracker.step(line);
            scan.code[i] = state != FenceLine::Outside;
            if let Some(start) = fence
                && matches!(state, FenceLine::Open | FenceLine::Outside)
            {
                scan.fences.insert(start, (i - 1, false));
                fence = None;
            }
            match state {
                FenceLine::Open => fence = Some(i),
                FenceLine::Close => {
                    scan.fences
                        .extend(fence.take().map(|start| (start, (i, true))));
                }
                FenceLine::Outside => braces.line(i, line, &mut scan.boxes),
                FenceLine::Inside => {}
            }
        }
        if let Some(start) = fence {
            scan.fences.insert(start, (lines.len() - 1, false));
        }
        for i in (0..lines.len()).rev() {
            let bare = !scan.code[i] && lines[i].trim_matches([' ', '\t']) == ":::";
            scan.bare_colons[i] = if bare {
                Some(i)
            } else {
                scan.bare_colons[i + 1]
            };
        }
        scan
    }

    pub fn colon_close(&self, open: usize) -> Option<usize> {
        self.bare_colons[open + 1]
    }
}

/// Pairs `{{` with `}}`. Single braces are tracked within a line so that
/// `{{x^{2}}}` closes where the author meant it to.
#[derive(Default)]
struct Braces {
    /// Open `{{`: position, and the single braces that were open before it.
    stack: Vec<(Pos, usize)>,
    singles: usize,
}

impl Braces {
    fn line(&mut self, index: usize, line: &str, boxes: &mut HashMap<Pos, Pos>) {
        self.singles = 0;
        let bytes = line.as_bytes();
        let mut i = plugin_args_end(line).unwrap_or(0);
        while i < bytes.len() {
            let byte = bytes[i];
            if byte == b'\\' {
                i += 2;
                continue;
            }
            let run = bytes[i..].iter().take_while(|b| **b == byte).count();
            match byte {
                b'`' => i = code_end(line, i, run).unwrap_or(i + run),
                b'{' => {
                    for pair in 0..run / 2 {
                        self.stack.push(((index, i + pair * 2), self.singles));
                        self.singles = 0;
                    }
                    self.singles += run % 2;
                    i += run;
                }
                b'}' => {
                    self.close(index, i, run, boxes);
                    i += run;
                }
                _ => i += run,
            }
        }
    }

    fn close(&mut self, line: usize, mut at: usize, mut run: usize, boxes: &mut HashMap<Pos, Pos>) {
        while run > 0 {
            if self.stack.is_empty() || run <= self.singles {
                self.singles = self.singles.saturating_sub(run);
                return;
            }
            // One brace too few for the open singles plus a pair: a single
            // brace was never closed, so the pair wins (`{{ a { b }}`).
            let singles = if run == self.singles + 1 && run >= 2 {
                run - 2
            } else {
                self.singles
            };
            at += singles;
            run -= singles;
            self.singles = 0;
            if run < 2 {
                return;
            }
            if let Some((open, before)) = self.stack.pop() {
                boxes.insert(open, (line, at));
                self.singles = if open.0 == line { before } else { 0 };
            }
            at += 2;
            run -= 2;
        }
    }
}

/// End of the code span opened by the backtick run at `start`, in one line.
pub(crate) fn code_end(line: &str, start: usize, run: usize) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut i = start + run;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        let len = bytes[i..].iter().take_while(|b| **b == b'`').count();
        i += len;
        if len == run {
            return Some(i);
        }
    }
    None
}

/// Braces in the argument list of a block plugin are not box delimiters.
fn plugin_args_end(line: &str) -> Option<usize> {
    let text = skip_indent(line).strip_prefix('@')?;
    let open = line.len() - text.len() + name_len(text);
    (line.as_bytes().get(open) == Some(&b'(')).then(|| args_end(line, open))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxes(source: &str) -> Vec<(Pos, Pos)> {
        let lines: Vec<&str> = source.lines().collect();
        let mut found: Vec<_> = Scan::new(&lines).boxes.into_iter().collect();
        found.sort();
        found
    }

    #[test]
    fn pairs_nest() {
        assert_eq!(
            boxes("@a(){{\n@b(){{\n}}\n}}"),
            [((0, 4), (3, 0)), ((1, 4), (2, 0))]
        );
        // An unclosed box does not take the closer of a later one.
        assert_eq!(boxes("@a(){{\n@b(){{\n}}"), [((1, 4), (2, 0))]);
    }

    #[test]
    fn single_braces() {
        assert_eq!(boxes("{{x^{2}}}"), [((0, 0), (0, 7))]);
        assert_eq!(boxes("{{ a { b }}"), [((0, 0), (0, 9))]);
        assert_eq!(boxes("{{\na {\n}}"), [((0, 0), (2, 0))]);
    }

    #[test]
    fn code_and_escapes_are_skipped() {
        assert_eq!(boxes("{{\n```\n}}\n```\n}}"), [((0, 0), (4, 0))]);
        assert_eq!(boxes("{{ `}}` \\}\\} }}"), [((0, 0), (0, 13))]);
        assert_eq!(boxes("{{\n```\n}}"), []);
    }
}

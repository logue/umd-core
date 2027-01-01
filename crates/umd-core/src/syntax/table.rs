//! Pipe tables.
//!
//! A table whose second line is a separator and that uses no UMD notation is
//! a GFM table. Every other table is a UMD table: cells can span (`|>` to the
//! left neighbor, `|^` to the cell above), carry decoration prefixes, and be
//! headers (`~`); an `h` after the last pipe makes the first row the head.

use crate::decoration::{self, Style};
use crate::parser::ParserOptions;

use super::scan::code_end;

#[derive(Debug, Default)]
pub(crate) struct Cell {
    pub text: String,
    pub header: bool,
    pub style: Style,
    pub align: Option<&'static str>,
    pub colspan: usize,
    pub rowspan: usize,
}

#[derive(Debug)]
pub(crate) struct Table {
    /// Written in UMD notation.
    pub umd: bool,
    /// The first row is the table head.
    pub head: bool,
    pub rows: Vec<Vec<Cell>>,
}

/// A line that belongs to a table.
pub(crate) fn is_row(line: &str) -> bool {
    let line = line.trim();
    // `||text||` at the start of a line is a spoiler.
    line.starts_with('|')
        && !line.strip_prefix("||").is_some_and(|rest| {
            rest.find("||")
                .is_some_and(|at| at > 0 && !rest[..at].contains('|'))
        })
}

/// The separator line of a GFM table.
pub(crate) fn is_separator(line: &str) -> bool {
    let line = line.trim();
    line.contains('-')
        && line.contains('|')
        && cells(line).iter().all(|cell| alignment(cell).is_some())
}

/// Column alignment of a separator cell; `None` if it is not one.
fn alignment(cell: &str) -> Option<Option<&'static str>> {
    let (start, rest) = cell.strip_prefix(':').map_or((false, cell), |r| (true, r));
    let (end, dashes) = rest.strip_suffix(':').map_or((false, rest), |r| (true, r));
    if dashes.is_empty() || !dashes.bytes().all(|b| b == b'-') {
        return None;
    }
    Some(match (start, end) {
        (true, true) => Some("center"),
        (true, false) => Some("left"),
        (false, true) => Some("right"),
        (false, false) => None,
    })
}

/// Split a row at its pipes, except escaped ones and those in code.
fn cells(line: &str) -> Vec<&str> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let bytes = line.as_bytes();
    let (mut cells, mut start, mut i) = (Vec::new(), 0, 0);
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'`' => {
                let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
                i = code_end(line, i, run).unwrap_or(i + run) - 1;
            }
            b'|' => {
                cells.push(line[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    let last = line[start..].trim();
    if !last.is_empty() {
        cells.push(last);
    }
    cells
}

pub(crate) fn parse(lines: &[&str], options: &ParserOptions) -> Table {
    let separator = lines.get(1).is_some_and(|line| is_separator(line));
    let mut head = separator;
    let mut rows: Vec<Vec<&str>> = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        if i == 1 && separator {
            continue;
        }
        let mut line = line.trim();
        if i == 0
            && let Some(rest) = line.strip_suffix('h').filter(|rest| rest.ends_with('|'))
        {
            line = rest;
            head = true;
        }
        rows.push(cells(line));
    }
    let umd = !separator
        || rows.iter().flatten().any(|cell| {
            matches!(*cell, ">" | "^") || decoration::strip_prefixes(cell, options).is_some()
        });
    if umd {
        let mut table = spans(rows, head, options);
        if separator {
            table.rows[0].iter_mut().for_each(|cell| cell.header = true);
        }
        return table;
    }
    let aligns: Vec<_> = cells(lines[1])
        .iter()
        .map(|cell| alignment(cell).flatten())
        .collect();
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(r, row)| {
            (0..aligns.len())
                .map(|c| Cell {
                    text: row.get(c).copied().unwrap_or("").to_string(),
                    header: r == 0,
                    align: aligns[c],
                    colspan: 1,
                    rowspan: 1,
                    ..Cell::default()
                })
                .collect()
        })
        .collect();
    Table {
        umd: false,
        head: true,
        rows,
    }
}

fn spans(mut rows: Vec<Vec<&str>>, head: bool, options: &ParserOptions) -> Table {
    for row in &mut rows {
        // `| |^ | x |`: the space before `|^` is not a cell of its own.
        let mut c = 0;
        while c + 1 < row.len() {
            if row[c].is_empty() && row[c + 1] == "^" {
                row.remove(c);
            }
            c += 1;
        }
    }
    // Each position belongs to the cell at `owner`, which grows to cover it.
    let mut owners: Vec<Vec<(usize, usize)>> = Vec::with_capacity(rows.len());
    let mut sizes: Vec<Vec<(usize, usize)>> =
        rows.iter().map(|row| vec![(1, 1); row.len()]).collect();
    for (r, row) in rows.iter().enumerate() {
        let mut owner_row: Vec<(usize, usize)> = Vec::with_capacity(row.len());
        while owner_row.len() < row.len() {
            let c = owner_row.len();
            // A cell continues downward only over its full width. Otherwise
            // cells would overlap, so the mark stays visible as text.
            let above = (row[c] == "^" && r > 0)
                .then(|| owners[r - 1].get(c).copied())
                .flatten()
                .filter(|owner| owner.1 == c);
            if let Some(owner) = above {
                let width = sizes[owner.0][owner.1].1;
                let covered = row.get(c..c + width);
                if covered.is_some_and(|cells| cells.iter().all(|t| matches!(*t, "^" | ">"))) {
                    sizes[owner.0][owner.1].0 += 1;
                    owner_row.extend(std::iter::repeat_n(owner, width));
                    continue;
                }
            }
            let left = (row[c] == ">")
                .then(|| owner_row.last().copied())
                .flatten()
                .filter(|owner| owner.0 == r);
            if let Some(owner) = left {
                sizes[r][owner.1].1 += 1;
            }
            owner_row.push(left.unwrap_or((r, c)));
        }
        owners.push(owner_row);
    }
    let rows = rows
        .iter()
        .enumerate()
        .map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|(c, _)| owners[r][*c] == (r, *c))
                .map(|(c, text)| {
                    let (rowspan, colspan) = sizes[r][c];
                    Cell {
                        rowspan,
                        colspan,
                        ..cell(text, options)
                    }
                })
                .collect()
        })
        .collect();
    Table {
        umd: true,
        head,
        rows,
    }
}

/// Read the `~` marker and the decorations in front of a cell's text.
fn cell(text: &str, options: &ParserOptions) -> Cell {
    let strip_header = |text: &str| {
        text.strip_prefix('~')
            .filter(|rest| !rest.starts_with('~'))
            .map(|rest| rest.trim_start().to_string())
    };
    let before = strip_header(text);
    let mut header = before.is_some();
    let text = before.unwrap_or_else(|| text.to_string());
    let (style, mut text) = match decoration::strip_prefixes(&text, options) {
        Some((style, rest)) => (style, rest.to_string()),
        None => (Style::default(), text),
    };
    if let Some(rest) = strip_header(&text) {
        header = true;
        text = rest;
    }
    Cell {
        text,
        header,
        style,
        ..Cell::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(source: &str) -> Vec<Vec<(String, usize, usize)>> {
        let lines: Vec<&str> = source.lines().collect();
        parse(&lines, &ParserOptions::default())
            .rows
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|c| (c.text, c.rowspan, c.colspan))
                    .collect()
            })
            .collect()
    }

    fn row(cells: &[(&str, usize, usize)]) -> Vec<(String, usize, usize)> {
        cells
            .iter()
            .map(|(t, r, c)| (t.to_string(), *r, *c))
            .collect()
    }

    #[test]
    fn spanning() {
        assert_eq!(
            layout("| A |> | B |\n| C | D | E |"),
            [
                row(&[("A", 1, 2), ("B", 1, 1)]),
                row(&[("C", 1, 1), ("D", 1, 1), ("E", 1, 1)])
            ]
        );
        assert_eq!(layout("| A |> |> |"), [row(&[("A", 1, 3)])]);
        // Both ways to write a cell that continues the one above.
        for second in ["| |^ | D |", "|^ | D |"] {
            assert_eq!(
                layout(&format!("| A | B |\n{second}")),
                [row(&[("A", 2, 1), ("B", 1, 1)]), row(&[("D", 1, 1)])]
            );
        }
        assert_eq!(
            layout("| A |> | B |\n| |^ |^ | C |"),
            [row(&[("A", 2, 2), ("B", 1, 1)]), row(&[("C", 1, 1)])]
        );
        // Not a rectangle.
        assert_eq!(
            layout("| A |> |\n|^ | C |"),
            [row(&[("A", 1, 2)]), row(&[("^", 1, 1), ("C", 1, 1)])]
        );
    }

    #[test]
    fn notation() {
        let parse = |s: &str| parse(&s.lines().collect::<Vec<_>>(), &ParserOptions::default());
        assert!(!parse("| A | B |\n|---|:-:|\n| C | D |").umd);
        assert!(parse("| A | B |\n| C | D |").umd);
        let table = parse("| COLOR(red): ~A | `a|b` \\| c |h\n| ~R | D |");
        assert!(table.head && table.umd);
        assert!(table.rows[0][0].header);
        assert_eq!(table.rows[0][0].style.classes, ["umd-color-red"]);
        assert_eq!(table.rows[0][1].text, "`a|b` \\| c");
        assert!(table.rows[1][0].header);
        assert!(!is_row("||spoiler|| text"));
        assert!(is_row("|| a | b |"));
    }
}

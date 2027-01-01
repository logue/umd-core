//! Document preparation: forbidden characters and comments.

use super::scan::{FenceLine, FenceTracker, code_end};
use crate::sanitizer::is_forbidden;

/// Normalize line endings and remove forbidden characters.
///
/// `allow_in_code` keeps BiDi and ASCII control characters inside fenced code
/// blocks; sanitizing them is then the host's responsibility.
pub(crate) fn clean(input: &str, allow_in_code: bool) -> String {
    let input = input.replace("\r\n", "\n").replace('\r', "\n");
    if !input.contains(|c| is_forbidden(c, false)) {
        return input;
    }
    let mut tracker = FenceTracker::default();
    let mut output = String::with_capacity(input.len());
    for line in input.split_inclusive('\n') {
        let in_code = tracker.step(line) == FenceLine::Inside;
        output.extend(
            line.chars()
                .filter(|c| !is_forbidden(*c, in_code && allow_in_code)),
        );
    }
    output
}

/// Remove `// …` and `/* … */`, except in code.
pub(crate) fn remove_comments(input: &str) -> String {
    if !input.contains("//") && !input.contains("/*") {
        return input.to_string();
    }
    let last_close = input.rfind("*/");
    let mut output = String::with_capacity(input.len());
    let mut tracker = FenceTracker::default();
    let mut in_comment = false;
    let mut line_start = 0;
    for line in input.split_inclusive('\n') {
        let start = line_start;
        line_start += line.len();
        if !in_comment && tracker.step(line) != FenceLine::Outside {
            output.push_str(line);
            continue;
        }
        let was_comment = in_comment;
        let (text, newline) = match line.strip_suffix('\n') {
            Some(text) => (text, "\n"),
            None => (line, ""),
        };
        let bytes = text.as_bytes();
        let kept_from = output.len();
        let (mut i, mut copied) = (0, 0);
        while i < bytes.len() {
            if in_comment {
                match text[i..].find("*/") {
                    Some(at) => {
                        i += at + 2;
                        copied = i;
                        in_comment = false;
                    }
                    None => {
                        i = bytes.len();
                        copied = i;
                    }
                }
                continue;
            }
            match bytes[i] {
                b'`' => {
                    let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
                    i = code_end(text, i, run).unwrap_or(i + run);
                }
                // An unclosed `/*` is ordinary text.
                b'/' if bytes.get(i + 1) == Some(&b'*')
                    && last_close.is_some_and(|at| at >= start + i + 2) =>
                {
                    output.push_str(&text[copied..i]);
                    in_comment = true;
                    i += 2;
                    copied = i;
                }
                // `scheme://` is not a comment.
                b'/' if bytes.get(i + 1) == Some(&b'/') => {
                    if i > 0 && matches!(bytes[i - 1], b':' | b'/') {
                        i += 1;
                    } else {
                        output.push_str(&text[copied..i]);
                        copied = bytes.len();
                        i = copied;
                    }
                }
                _ => i += 1,
            }
        }
        output.push_str(&text[copied..]);
        // Lines that were only comment disappear; others keep their break.
        if output.len() > kept_from || !(in_comment || was_comment) {
            output.push_str(newline);
        }
    }
    output
}

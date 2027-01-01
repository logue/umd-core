//! Plugin argument grammar.
//!
//! Arguments are comma-separated and trimmed. Each one is positional (`red`)
//! or `key=value`. A value that contains a comma, `=` or a bracket is wrapped
//! in double quotes, inside which `\"` and `\\` are escapes.

use std::collections::HashMap;

/// Arguments of one plugin call, in source order with duplicates merged.
#[derive(Debug, Default, Clone)]
pub(crate) struct Args {
    /// `(key, value)`. Positional arguments use their zero-based index as key.
    pub items: Vec<(String, String)>,
    /// Number of positional arguments.
    pub positional: usize,
    /// The list contains something the grammar does not allow.
    pub malformed: bool,
}

impl Args {
    pub fn parse(raw: &str) -> Self {
        let mut args = Args::default();
        if raw.trim().is_empty() {
            return args;
        }
        let mut seen: HashMap<String, usize> = HashMap::new();
        for piece in split_commas(raw) {
            let (key, value) = args.parse_piece(piece.trim());
            // The last argument wins, in the place of the first one.
            match seen.get(&key) {
                Some(&at) => args.items[at].1 = value,
                None => {
                    seen.insert(key.clone(), args.items.len());
                    args.items.push((key, value));
                }
            }
        }
        args
    }

    fn parse_piece(&mut self, piece: &str) -> (String, String) {
        if !piece.starts_with('"')
            && let Some((key, value)) = piece.split_once('=')
        {
            let (key, value) = (key.trim(), value.trim());
            let value =
                unquote(value).or_else(|| (!value.contains(['=', '"'])).then(|| value.to_string()));
            if let Some(value) = value.filter(|_| is_key(key)) {
                return (key.to_string(), value);
            }
            // Not a key-value pair. The host gets it as written.
            self.malformed = true;
        }
        let value = unquote(piece).unwrap_or_else(|| {
            self.malformed |= piece.starts_with('"');
            piece.to_string()
        });
        let index = self.positional;
        self.positional += 1;
        (index.to_string(), value)
    }

    /// The value when the call has exactly one, positional, argument.
    pub fn single(&self) -> Option<&str> {
        match self.items.as_slice() {
            [(_, value)] if self.positional == 1 => Some(value),
            _ => None,
        }
    }

    /// Match the arguments to declared parameter names. `None` when the list
    /// is malformed, has too many arguments, or uses an unknown key.
    pub fn bind<const N: usize>(&self, params: [&str; N]) -> Option<[Option<&str>; N]> {
        if self.malformed {
            return None;
        }
        let mut bound = [None; N];
        let mut index = 0;
        for (key, value) in &self.items {
            let slot = if index < self.positional && *key == index.to_string() {
                index += 1;
                index - 1
            } else {
                params.iter().position(|name| name == key)?
            };
            // An empty argument means "omitted".
            *bound.get_mut(slot)? = Some(value.as_str()).filter(|v| !v.is_empty());
        }
        Some(bound)
    }
}

/// kebab-case: lowercase ASCII letters and digits joined by single hyphens.
fn is_key(key: &str) -> bool {
    !key.is_empty()
        && key.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

fn split_commas(raw: &str) -> Vec<&str> {
    let bytes = raw.as_bytes();
    let (mut pieces, mut start, mut i) = (Vec::new(), 0, 0);
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                if let Some(end) = quoted_end(raw, i) {
                    i = end;
                }
            }
            b',' => {
                pieces.push(&raw[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    pieces.push(&raw[start..]);
    pieces
}

/// The contents of `text` when all of it is one quoted string.
pub(crate) fn unquote(text: &str) -> Option<String> {
    let inner = text.strip_prefix('"')?;
    let mut value = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return chars.as_str().is_empty().then_some(value),
            '\\' => match chars.next()? {
                escaped @ ('"' | '\\') => value.push(escaped),
                other => value.extend(['\\', other]),
            },
            _ => value.push(ch),
        }
    }
    None
}

/// `text[open]` is `"`. Return the index of its closing quote if this is a
/// well-formed quoted argument: it starts a value, and a separator follows it.
/// Anything else is an ordinary character, so an unclosed quote can never
/// swallow the content after the argument list.
pub(crate) fn quoted_end(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let before = bytes[..open]
        .iter()
        .rev()
        .find(|b| !b.is_ascii_whitespace());
    if !matches!(before, None | Some(b'(' | b',' | b'=')) {
        return None;
    }
    let mut i = open + 1;
    loop {
        match bytes.get(i)? {
            b'\\' => i += 2,
            b'"' => break,
            _ => i += 1,
        }
    }
    let after = bytes[i + 1..].iter().find(|b| !b.is_ascii_whitespace());
    matches!(after, None | Some(b',' | b')')).then_some(i)
}

/// `text[open]` is `(`. Return the index of the matching `)`.
pub(crate) fn args_end(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let (mut depth, mut i) = (0usize, open);
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'"' => {
                if let Some(end) = quoted_end(text, i) {
                    i = end;
                }
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Length in bytes of the plugin name at the start of `text` (0 if none).
pub(crate) fn name_len(text: &str) -> usize {
    if !text.starts_with(char::is_alphabetic) {
        return 0;
    }
    text.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
        .unwrap_or(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(raw: &str) -> Vec<(String, String)> {
        Args::parse(raw).items
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn positional_and_named() {
        assert_eq!(
            items("foo, arg=bar, buzz"),
            pairs(&[("0", "foo"), ("arg", "bar"), ("1", "buzz")])
        );
        assert_eq!(items("foo, 0=bar, 0=buzz"), pairs(&[("0", "buzz")]));
        assert_eq!(
            items("key=v1, n=2, key=v2"),
            pairs(&[("key", "v2"), ("n", "2")])
        );
    }

    #[test]
    fn quoting() {
        assert_eq!(items(r#""a, b", c"#), pairs(&[("0", "a, b"), ("1", "c")]));
        assert_eq!(items(r#""say \"hi\"""#), pairs(&[("0", r#"say "hi""#)]));
        assert_eq!(items(r#"bg="a=b""#), pairs(&[("bg", "a=b")]));
        assert_eq!(args_end(r#"("a)b", c) x)"#, 0), Some(9));
    }

    #[test]
    fn malformed_lists() {
        for raw in [
            "bg=a=b",
            "foo--bar=x",
            "-bg=x",
            "bg-=x",
            "Bg=x",
            "fg=\"red",
            "\"red",
        ] {
            assert!(Args::parse(raw).malformed, "{raw}");
        }
    }

    #[test]
    fn binding() {
        let params = ["text", "bg"];
        assert_eq!(
            Args::parse("red, gray").bind(params),
            Some([Some("red"), Some("gray")])
        );
        assert_eq!(
            Args::parse("bg=gray, text=red").bind(params),
            Some([Some("red"), Some("gray")])
        );
        assert_eq!(Args::parse(",red").bind(params), Some([None, Some("red")]));
        assert_eq!(Args::parse("a,b,c").bind(params), None);
        assert_eq!(Args::parse("x=1").bind(params), None);
    }
}

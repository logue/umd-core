//! Standard plugins: the ones the core turns into HTML itself.
//!
//! Markdown's inline notation is shorthand for these. `**x**` is
//! `&strong(){x};`, so both reach the same entry of the same table and there
//! is no second implementation that could disagree.

use crate::decoration::{self, Style};
use crate::html::{escape, escape_text};
use crate::parser::ParserOptions;
use crate::syntax::args::Args;

/// Delimiter runs and the standard plugin each one abbreviates.
const SHORTHANDS: [(u8, usize, &str); 9] = [
    (b'*', 2, "strong"),
    (b'*', 1, "em"),
    (b'_', 2, "u"),
    (b'_', 1, "em"),
    (b'~', 2, "del"),
    (b'%', 2, "s"),
    (b'|', 2, "spoiler"),
    (b'\'', 2, "b"),
    (b'\'', 3, "i"),
];

/// The plugin that a delimiter of `len` times `marker` stands for.
pub(crate) fn shorthand(marker: u8, len: usize) -> Option<&'static str> {
    SHORTHANDS
        .iter()
        .find(|(m, l, _)| *m == marker && *l == len)
        .map(|(_, _, name)| *name)
}

/// What a standard inline plugin does with its content.
pub(crate) enum Form {
    /// Surround the content.
    Wrap { open: String, close: String },
    /// The arguments are unusable: output the content alone.
    Unwrap,
    /// `&abbr(text){description};`: the content becomes an attribute.
    Abbr { text: String },
    /// The content is a formula, not markup.
    Math,
    /// Fixed HTML without content.
    Void(&'static str),
}

/// Look up a standard inline plugin. `None` means the name is not standard.
pub(crate) fn inline(name: &str, args: &Args, options: &ParserOptions) -> Option<Form> {
    let form = match name {
        "strong" | "em" | "b" | "i" | "u" | "s" | "del" | "dfn" | "kbd" | "samp" | "var"
        | "cite" | "q" | "small" | "sup" | "sub" => args
            .bind([])
            .map(|[]| wrap(format!("<{name}>"), format!("</{name}>"))),
        "spoiler" => args.bind([]).map(|[]| {
            wrap(
                r#"<span class="umd-spoiler" role="button" tabindex="0" aria-expanded="false">"#,
                "</span>",
            )
        }),
        "color" => args.bind(["text", "bg"]).and_then(|[text, bg]| {
            decoration::colors(text.unwrap_or(""), bg.unwrap_or(""), options).and_then(span)
        }),
        "size" => args
            .bind(["size"])
            .and_then(|[size]| decoration::size(size?, options).and_then(span)),
        "bdi" => attribute(args, "bdi", "dir", "dir", is_token),
        "bdo" => attribute(args, "bdo", "dir", "dir", is_token),
        "lang" => attribute(args, "span", "lang", "lang", is_token),
        "time" => attribute(args, "time", "datetime", "datetime", |_| true),
        "data" => attribute(args, "data", "value", "value", |_| true),
        "ruby" => args.bind(["reading"]).and_then(|[reading]| {
            Some(wrap(
                "<ruby>",
                format!(
                    "<rp>(</rp><rt>{}</rt><rp>)</rp></ruby>",
                    escape_text(reading?)
                ),
            ))
        }),
        "popover" => args.bind(["trigger"]).and_then(|[trigger]| {
            let (button, id) = popover_button(trigger?);
            Some(wrap(
                format!("{button}<span id=\"{id}\" popover>"),
                "</span>",
            ))
        }),
        "abbr" => args.bind(["text"]).map(|[text]| match text {
            Some(text) => Form::Abbr {
                text: text.to_string(),
            },
            None => wrap("<abbr>", "</abbr>"),
        }),
        "math" => Some(Form::Math),
        "br" => Some(Form::Void("<br />")),
        "wbr" => Some(Form::Void("<wbr />")),
        _ => return None,
    };
    Some(form.unwrap_or(Form::Unwrap))
}

fn wrap(open: impl Into<String>, close: impl Into<String>) -> Form {
    Form::Wrap {
        open: open.into(),
        close: close.into(),
    }
}

fn span(style: Style) -> Option<Form> {
    (!style.is_empty()).then(|| wrap(format!("<span{}>", style.attributes()), "</span>"))
}

fn attribute(
    args: &Args,
    tag: &str,
    param: &str,
    attr: &str,
    valid: fn(&str) -> bool,
) -> Option<Form> {
    let [value] = args.bind([param])?;
    let attr = match value {
        Some(value) if valid(value) => format!(" {attr}=\"{}\"", escape(value)),
        Some(_) => return None,
        None => String::new(),
    };
    Some(wrap(format!("<{tag}{attr}>"), format!("</{tag}>")))
}

/// Letters, digits and hyphens, which covers `dir` and language tags.
fn is_token(value: &str) -> bool {
    value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A standard block plugin, with its arguments resolved.
#[derive(Debug, Clone)]
pub(crate) enum BlockForm {
    Detail {
        summary: Option<String>,
        open: bool,
    },
    Popover {
        trigger: String,
    },
    Math,
    Clear,
    /// The arguments are unusable: output the content alone.
    Unwrap,
}

/// Look up a standard block plugin. `None` means the name is not standard.
pub(crate) fn block(name: &str, args: &Args) -> Option<BlockForm> {
    let form = match name {
        "detail" => args.bind(["summary", "open"]).and_then(|[summary, open]| {
            let open = match open {
                None | Some("false") => false,
                Some("open" | "true") => true,
                Some(_) => return None,
            };
            Some(BlockForm::Detail {
                summary: summary.map(str::to_string),
                open,
            })
        }),
        "popover" => args.bind(["trigger"]).and_then(|[trigger]| {
            Some(BlockForm::Popover {
                trigger: trigger?.to_string(),
            })
        }),
        "clear" => args.bind([]).map(|[]| BlockForm::Clear),
        "math" => Some(BlockForm::Math),
        _ => return None,
    };
    Some(form.unwrap_or(BlockForm::Unwrap))
}

/// The button that opens a popover, and the id the popover must have.
pub(crate) fn popover_button(trigger: &str) -> (String, String) {
    let id = format!("umd-popover-{}", uuid::Uuid::new_v4().simple());
    let button = format!(
        "<button command=\"show-popover\" commandfor=\"{id}\">{}</button>",
        escape_text(trigger)
    );
    (button, id)
}

/// Convert a LaTeX formula to MathML.
pub(crate) fn math(formula: &str, block: bool) -> String {
    thread_local! {
        static CONVERTER: Option<math_core::LatexToMathML> =
            math_core::LatexToMathML::new(math_core::MathCoreConfig::default(), vec![]).ok();
    }
    let formula = formula.trim();
    if formula.is_empty() {
        return String::new();
    }
    let display = if block {
        math_core::MathDisplay::Block
    } else {
        math_core::MathDisplay::Inline
    };
    CONVERTER
        .with(|converter| {
            let converted = converter
                .as_ref()?
                .convert_with_local_state(formula, display)
                .ok()?;
            Some(converted.mathml)
        })
        .unwrap_or_else(|| {
            let formula = escape(formula);
            format!(
                "<span class=\"umd-math-error\" data-math-source=\"{formula}\">{formula}</span>"
            )
        })
}

/// Placeholder for a plugin the core does not know. The content is escaped
/// source text; interpreting it is up to the host.
pub(crate) fn template(classes: &str, name: &str, args: &Args, content: &str) -> String {
    let mut out = format!("<template class=\"umd-plugin {classes} umd-plugin-{name}\">");
    for (key, value) in &args.items {
        out += &format!(
            "<data value=\"{}\">{}</data>",
            escape(key),
            escape_text(value)
        );
    }
    out += &escape_text(content);
    out += "</template>";
    out
}

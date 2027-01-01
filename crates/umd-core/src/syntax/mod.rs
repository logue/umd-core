//! Grammar: from source text to blocks and inline nodes.
//!
//! - `source`: whole-document preparation (forbidden characters, comments)
//! - `scan`: per-container lookup tables (code fences, `{{ }}` pairs, `:::`)
//! - `args`: the argument grammar shared by every plugin form
//! - `block` / `inline`: the parsers
//! - `table`: pipe tables

pub(crate) mod args;
pub(crate) mod block;
pub(crate) mod inline;
pub(crate) mod scan;
pub(crate) mod source;
pub(crate) mod table;

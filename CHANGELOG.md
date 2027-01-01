# Changelog

All notable changes to this project are documented in this file.

The format is based on Keep a Changelog.

## [Unreleased]

The parser was rewritten on the basis of the design decision record
(`apps/docs/src/ja/guide/adr.md`). Plugin calls are now the foundation of the language, and Markdown's
inline notation is shorthand for them: `**text**` means `&strong(){text};`.

### Added

- Standard inline plugins `strong`, `em`, `b`, `i`, `u`, `s` and `del`.
- Markdown, footnotes and other plugins work inside the content of standard plugins.
- `@detail(summary, open){{ … }}` outputs `<details>`.
- `key=value` arguments, quoted arguments and omitted arguments (`&color(,red){text};`).
- `black` and `white` as colors, with `umd-color-*` and `umd-bg-*` classes in the reference CSS.
- `ParserOptions.colors`, `sizes` and `allowed_schemes`. They and `allow_bidi_in_code_blocks` are also
  available in JavaScript.
- `integrity` on links: `[text](url){sha256-…}`.
- Link destinations may contain spaces.

### Changed

- **Breaking:** block plugins are output with the class `umd-block-plugin` instead of `umd-plugin-block`.
- **Breaking:** the heading `id` is on the heading element instead of an inserted `<a class="anchor">`.
  Headings without an explicit id get `h{level}-{number}`. `[text](#foo)` finds `{#foo}`, which is output
  as `h-foo`.
- **Breaking:** HTML tags in the source are shown as text instead of being replaced by a comment.
- **Breaking:** indented text is no longer a code block. Use fences.
- **Breaking:** a link with a forbidden scheme is output as its source text instead of an empty link.
  `blob:` is forbidden by default.
- **Breaking:** IDN links only get the class `umd-idn-warning-link`. The `data-idn-warning` attribute and
  the icon element were removed; the reference CSS shows the icon.
- **Breaking:** the nesting limit counts block plugins and Markdown shorthand too.
- **Breaking:** `:::name(args)` is not a plugin. Write `:::name args`.
- **Breaking:** ASCII control characters are removed inside code blocks too, unless
  `allow_bidi_in_code_blocks` is enabled.
- **Breaking:** the module `umd::extensions` was removed. `umd::extensions::media` is now `umd::media`.
- The WebAssembly file is about 70% smaller (1.56 MB to 0.46 MB). comrak, regex, ammonia, maud, base64,
  once_cell and unicode-segmentation are no longer dependencies.
- Inline `&popover` uses `<span popover>`, which is valid inside a paragraph.
- Reorganized the repository: the crate is now in `crates/umd-core`, the npm package in
  `packages/universal-markdown` and the reference CSS in `packages/reference-css`. `build.sh` was
  replaced by `pnpm run build`.
- The npm package keeps its built files in `dist/`. Its exported paths are unchanged.
- The minimum Rust version is now 1.100.1.

### Fixed

- Markdown inside decorated lines (`CENTER: **text**`) and nested plugins was not converted.
- Indeterminate tasks (`- [-]`) output an internal marker.
- Alerts (`> [!NOTE]`) with several blocks were not converted.
- Heading ids were lost or assigned to the wrong heading.
- Cell spans: wrong `colspan` and `rowspan`, and an extra empty cell at the end of each row.
- Block elements were output inside `<p>`.

## [0.2.0] - 2026-09-10

### Added

- Publishing and maintenance documentation.
- `ParserOptions.allow_bidi_in_code_blocks` (default: `false`) to preserve BiDi control characters
  inside fenced code blocks. They are still always removed elsewhere.
- Text outline styles (`components/outline.scss`), vertical alignment (`umd-v-*`) and text size
  (`umd-text-size-*`) classes, and `abbr[title]` styling in the reference CSS.

### Changed

- Reference CSS: renamed the Bootstrap-style classes to the `umd-*` prefix, replaced physical
  properties with CSS logical properties, and replaced hard-coded hex values with OKLCH palette
  variables. The semantic tokens `--umd-color-primary/success/danger/warning` were removed in favor
  of `light-dark()`.

### Fixed

- **Inline/block plugin nesting corrupted output** (`&function(args){content};` /
  `@function(args){{content}}`). `protect_inline_plugins`
  (`src/extensions/plugins/inline.rs`) and `protect_block_plugins`
  (`src/extensions/plugins/block.rs`) previously turned plugin calls into markers
  using whole-text regex passes that matched greedily up to the _first_ closing
  delimiter. In practice this meant: a standard plugin nested more than one level
  inside another's `content` (`&color(blue){outer &abbr(t){d}; end};`) corrupted
  the marker stream, leaking fragments of the inner call as literal text; a
  plugin's `args` containing any unescaped `)` — most commonly a Markdown link,
  e.g. `&abbr([HTML](exp.html)){Hyper Text Markup Language};` — failed to match
  at all; and two sibling or nested block plugins sharing a multiline
  `{{...}}` body could have the first plugin's lazy content match swallow into
  its neighbor's closing `}}`, corrupting both. Both functions are now a single
  left-to-right scan (`parse_inline_plugin_at` / `parse_block_plugin_at`) that
  tracks delimiter nesting depth via new shared helpers
  `scan_balanced`/`scan_balanced_double` (`src/extensions/plugins/mod.rs`),
  so nested calls and parenthesized args resolve correctly at arbitrary depth.
  Marker formats and restore-side behavior (`restore_markers`, the `expand()`
  second-pass sweep, `max_inline_nesting`) are unchanged. Note that a plugin's
  `args`/`content` is still captured as opaque text rather than reparsed for
  nested plugins or Markdown — see
  [known-issues.md](apps/docs/src/ja/guide/known-issues.md) for what that does and
  doesn't cover after this fix.

### Removed (BREAKING)

- Native Mermaid SSR (`mermaid-rs-renderer`) and Syntect-based syntax highlighting have been
  removed from `umd-core`. `render()`/`parse()` output no longer contains rendered Mermaid SVG
  (`<figure class="umd-code-block-mermaid umd-mermaid-diagram">...<svg>...`) or
  syntect-highlighted spans (`umd-syntect-highlight`, `data-highlighted="true"`). Fenced code
  blocks are now always emitted as plain `<figure class="umd-code-block"><pre><code
class="language-*">...</code></pre></figure>`, regardless of language — including `mermaid`.
  Rendering and highlighting are host application (Layer 2/3) responsibilities; see
  [code-block-specification.md](apps/docs/src/ja/spec/code-block-specification.md). Rationale: both were
  native-only dependencies (they could never build for `wasm32`, so they were never actually
  part of the WASM binary despite earlier `PLAN.md` notes to the contrary) and represent
  domain-specific visual rendering that the 3-layer architecture places outside core
  ([architecture.md](apps/docs/src/ja/guide/architecture.md)).

## [0.1.1] - 2026-05-19

### Added

- Visual warning for links to punycode and non-ASCII domains.
- Protection against bidirectional text attacks.
- Removal of invisible characters everywhere except in code blocks.

### Changed

- Renamed the npm package to `universal-markdown`.
- The build script normalizes the npm package metadata.
- Updated Rust to 1.95.0.

## [0.1.0] - 2026-03-03

Requires Rust 1.93.1 or later (edition 2024). Targets native Rust and `wasm32-unknown-unknown`.

### Added

- Initial public release of Universal Markdown (`umd`).
- CommonMark and GFM-compatible parsing pipeline (tables, strikethrough, task lists, footnotes).
- UMD legacy syntax compatibility (decorators, plugins, block quotes) and extension modules.
- Semantic inline and block extensions (`&badge`, `&ruby`, `COLOR()`, `CENTER:`, etc.).
- Media auto-detection from image syntax (image, video, audio, download), with automatic block or
  inline output and alignment prefixes.
- Math output as MathML, popovers (inline and block) and inline code color swatches.
- Native Mermaid SSR and Syntect highlighting support.
- Frontmatter extraction (YAML/TOML) and structured footnote output.
- WASM bindings for browser integration.

### Security

- HTML input is sanitized by default.
- Dangerous URL schemes are blocked (`javascript:`, `data:`, `vbscript:`, `file:`).
- Plugin output is emitted as `<template>` elements for processing by the host.

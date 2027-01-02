# Universal Markdown (UMD)

A markup language built on a plugin syntax, written in Rust. It runs as a Rust crate and as WebAssembly.

Markdown notation is shorthand for standard plugins: `**text**` means `&strong(){text};`. Documents are written and look like Markdown, but the generated HTML is different, for example in heading anchors. Compatibility with CommonMark output is not a goal.

## Documentation

**<https://logue.dev/umd-core/>**

The documentation is in Japanese. Please use your browser's translation feature to read it in another language.

ドキュメントは上記のサイトにあります。

- [Getting started / はじめに](https://logue.dev/umd-core/guide/getting-started.html)
- [Syntax / 仕様](https://logue.dev/umd-core/spec/)
- [Changelog / 変更履歴](https://github.com/logue/umd-core/blob/master/CHANGELOG.md)

## Quick start

Rust (`cargo add umd`):

```rust
let html = umd::parse("This is **bold** text.");
assert_eq!(html, "<p>This is <strong>bold</strong> text.</p>");
```

JavaScript (`npm install universal-markdown`):

```javascript
import init, { parse } from 'universal-markdown';

await init();
const html = parse('This is **bold** text.');
```

## License

[Apache License 2.0](https://github.com/logue/umd-core/blob/master/LICENSE)

[![GitHub Sponsors](https://img.shields.io/github/sponsors/logue?label=Sponsor&logo=github&color=ea4aaa)](https://github.com/sponsors/logue)

# インライン型プラグイン（実装済み）

**最終更新**: 2027年1月1日

インライン型の標準プラグインの一覧です。Markdown記法との対応は [plugin-system.md](plugin-system.md) を参照してください。

以下に挙げる関数はすべて「標準プラグイン」（ビルトインとして認識され、汎用の
`<template class="umd-plugin umd-plugin-inline umd-plugin-{name}">` へのフォールバックを経由せず、直接
セマンティックなHTMLを出力する）です。ブロック型の標準プラグイン
（`@math` / `@popover` / `@clear` / `@detail`。[plugin-system.md](plugin-system.md)参照）
のインライン版にあたり、実装は `crates/umd-core/src/standard.rs` にあります。
中身はMarkdownとして解釈します。
これら以外の未知の関数名は標準プラグインではないため、汎用の
`<template class="umd-plugin umd-plugin-inline umd-plugin-{name}">` にフォールバックします。

## 主要な構文

### 文字装飾・見た目

- `&color(fg,bg){text};`
  - 文字色・背景色を指定するインライン装飾です。
  - キー名は `text`（文字色）と `bg`（背景色）です。`&color(,bg){text};` のように文字色を省略できます。
  - 色名（`umd-color-*`/`umd-bg-*`）または HEX 形式（要`allow_hex_colors`）を受け付けます。色名は `ParserOptions.colors` で変更できます。
  - 既定の色名: `black` `white` `blue` `indigo` `violet` `purple` `pink` `red` `orange` `amber` `yellow` `lime` `green` `teal` `cyan` `brown` `gray` `pewter`
  - 一覧にない色名を指定すると、中身だけを出力します。
- `&size(value){text};`
  - 文字サイズを指定するインライン装飾です。
  - 既定では `xs` / `sm` / `lg` / `xl` のキーワードのみ受け付け、`umd-text-size-*` クラスに変換されます。
  - `ParserOptions.allow_custom_font_size`（既定: `false`）を有効にすると、任意の rem/px/数値もインラインスタイルとして受け付けます（無制限のサイズ指定は信頼できないコンテキストでの乱用を防ぐためオプトインです）。

### 強調

- `&strong{text};` `&em{text};` `&b{text};` `&i{text};` `&u{text};` `&s{text};` `&del{text};`
  - 同名のタグで囲みます。

### 置換・要素化

- `&sup(text);`
  - `<sup>` で囲みます。
- `&sub(text);`
  - `<sub>` で囲みます。
- `&lang(locale){text};`
  - `<span lang="...">` で囲みます。
- `&abbr(text){description};`
  - `<abbr title="...">` で囲みます。
- `&ruby(reading){text};`
  - `<ruby>` で囲み、ルビ表示を行います。
- `&spoiler(text);`
  - `&spoiler{text};`
  - `<span class="umd-spoiler" role="button" tabindex="0" aria-expanded="false">` で囲みます。
  - Discord風の `||text||` も同じ `umd-spoiler` を出力しますが、`&...` 構文ではないためこの文書の一覧には含めていません（クリック時の `aria-expanded` トグル等インタラクションはホスト側アプリの責務です）。

### セマンティック HTML

- `&dfn(text);`
  - `<dfn>` で囲みます。
- `&kbd(text);`
  - `<kbd>` で囲みます。
- `&samp(text);`
  - `<samp>` で囲みます。
- `&var(text);`
  - `<var>` で囲みます。
- `&cite(text);`
  - `<cite>` で囲みます。
- `&q(text);`
  - `<q>` で囲みます。
- `&small(text);`
  - `<small>` で囲みます。
- `&time(datetime){text};`
  - `<time datetime="...">` で囲みます。
- `&data(value){text};`
  - `<data value="...">` で囲みます。
- `&bdi(dir){text};`
  - `<bdi dir="...">` で囲みます。`&bdi{text};` は `dir` を付けません。
- `&bdo(dir){text};`
  - `<bdo dir="...">` で囲みます。

### 改行・分割

- `&wbr;`
  - `<wbr>` を挿入します。
- `&br;`
  - `<br />` を挿入します。

## 実装の主担当

- `crates/umd-core/src/standard.rs`
- `crates/umd-core/src/syntax/inline.rs`

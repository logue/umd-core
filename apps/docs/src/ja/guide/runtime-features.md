# 実行時機能（フロントマター・脚注・出力）

**最終更新**: 2027年1月1日

パーサーの入出力と実行時オプションに関する仕様です。

## フロントマター

- YAML (`---`) / TOML (`+++`) を抽出
- HTML 出力には含めない
- `ParseResult.frontmatter` で取得

## 脚注

- CommonMark 脚注を有効化
- `parse_with_frontmatter*` は本文と脚注セクションを分離

```rust
pub struct ParseResult {
    pub html: String,
    pub frontmatter: Option<Frontmatter>,
    pub footnotes: Option<String>,
}
```

- `parse` は `html` + `footnotes` を結合した文字列を返却

標準プラグインと糖衣構文の中でも脚注を参照できます。標準外プラグインの中は解釈しません。

## カスタムヘッダーID

`id` は見出しタグ自身の属性です。

| 入力 | 出力 |
| ---- | ---- |
| `## 見出し {#foo}` | `<h2 id="h-foo">見出し</h2>` |
| `## 見出し`（文書で3番目） | `<h2 id="h2-3">見出し</h2>` |

- 指定したIDには、ページ側の要素と衝突しないように `h-` が付きます。
- `[リンク](#foo)` は、`{#foo}` を持つ見出しがあれば `#h-foo` に変換されます。
- IDに使えるのは、文字（日本語を含む）・数字・`-`・`_` です。
- 1行に複数あるときは最後のものが有効です。

## Base URL

- `ParserOptions.base_url` で `/path` を自動解決
- 外部 URL は変更しない

## ParserOptions

| Rust | JavaScript | 既定値 | 内容 |
| ---- | ---------- | ------ | ---- |
| `gfm_extensions` | `gfmExtensions` | `true` | 表・自動リンク・タスクリスト・脚注 |
| `max_inline_nesting` | `maxInlineNesting` | `5` | 標準プラグインの入れ子の上限。ブロックとインライン、糖衣構文を合わせて数える |
| `base_url` | `baseUrl` | なし | `/path` の前に付けるURL |
| `colors` | `colors` | 18色 | `&color()` / `COLOR()` で使える色名 |
| `sizes` | `sizes` | `xs` `sm` `lg` `xl` | `&size()` / `SIZE()` で使えるサイズ名 |
| `allow_hex_colors` | `allowHexColors` | `false` | HEX形式の色を許可する |
| `allow_custom_font_size` | `allowCustomFontSize` | `false` | 任意のサイズを許可する |
| `allowed_schemes` | `allowedSchemes` | なし | `data`・`blob`・`file` のうち許可するもの |
| `allow_bidi_in_code_blocks` | `allowBidiInCodeBlocks` | `false` | コードブロックの中の制御文字を残す |
| `allow_fragment_extension_hint` | `allowFragmentExtensionHint` | `false` | `#.png` をメディアの判定に使う |
| `icons` | `icons` | Iconify | 出力に入れるアイコンのHTML |

`umd_extensions` と `max_heading_level` は互換のために残していますが、効果はありません。

## 実装の主担当

- `crates/umd-core/src/lib.rs`
- `crates/umd-core/src/frontmatter.rs`
- `crates/umd-core/src/parser.rs`
- `crates/umd-core/src/render.rs`

## 主なテスト

- `crates/umd-core/tests/base_url.rs`
- `crates/umd-core/examples/test_frontmatter.rs`
- `crates/umd-core/examples/test_footnotes.rs`
- `crates/umd-core/examples/test_header_id.rs`

## 既知の問題

[known-issues.md](known-issues.md) を参照してください。

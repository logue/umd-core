# UMD拡張構文

**最終更新**: 2027年1月1日

Universal Markdown 独自の構文拡張をまとめた仕様です。

## 主要機能

- UMD 強調構文
  - `''太字''` -> `<b>`
  - `'''斜体'''` -> `<i>`
  - `__下線__` -> `<u>`
- UMD 取り消し線
  - `%%...%%` -> `<s>`
- Spoiler
  - `||...||`
  - `&spoiler{...};`
- 定義リスト
  - `:term|definition`

## ブロック装飾プレフィックス

行頭プレフィックスで段落/ブロックを装飾します。

- インライン方向の配置: `START:`, `CENTER:`, `END:`, `JUSTIFY:`
- ブロック方向の配置: `V-START:`, `V-CENTER:`, `V-END:`, `BASELINE:`
- その他: `TRUNCATE:`
- 色: `COLOR(...)`
- サイズ: `SIZE(...)`
- 複合指定: `SIZE(...): COLOR(...): CENTER: ...`

`START`/`END`/`V-START`/`V-CENTER`/`V-END` は論理方向の名称です（物理方向の
`LEFT`/`RIGHT`/`TOP`/`BOTTOM`ではありません）。縦書きや`dir="rtl"`のような
右から左に書く言語でも、"start"/"end"（または"block-start"/"block-end"）は
自動的に反転しますが、`LEFT`/`TOP`のような物理名称は反転しないため、この
表記に統一しています（CSS論理プロパティとの対応は
[PLAN.md の「CSS 論理プロパティ方針」](https://github.com/logue/umd-core/blob/master/PLAN.md) 参照）。

配置だけの行（`CENTER:` など）は、次のブロックに適用されます。

| 次のブロック | 付くクラス |
| ------------ | ---------- |
| 表・コードブロック・標準外プラグイン・画像 | `umd-block-*` |
| 標準プラグイン・リスト・引用など | `umd-block-*` を持つ `<div>` で囲む |
| 段落 | `umd-start` など |

## インライン装飾関数

- 見た目: `&color`, `&size`（既定はキーワードサイズ `xs`/`sm`/`lg`/`xl` のみ。詳細は [inline-plugins.md](inline-plugins.md)）
- セマンティック: `&abbr`, `&ruby`, `&time`, `&kbd`, `&cite` など
- 改行/折返し: `&br;`, `&wbr;`

## ネスト深度制限

標準プラグインの入れ子には上限があります。ブロックとインラインを合わせて数え、`**` などの糖衣構文も1階層です。

- 設定: `ParserOptions.max_inline_nesting`
- 既定値: `Some(5)`（`None` または `Some(0)` では、安全のための固定の上限だけが働きます）
- 超過時: 元の記述を `<span class="umd-error-deep-recursive">` に入れます
- 引数が不正で中身だけになったプラグインは数えません

## ノート / コールアウトブロック

GFM Alert 風の `> [!TYPE]` ブロック引用を、`<aside class="umd-note umd-note-{type}">` の
ノート/コールアウトブロックに変換します。

構文:

```markdown
> [!NOTE]
> 補足情報。
```

対応タイプ（エイリアスは正規タイプに解決されます）:

- `NOTE`（エイリアス: `SUCCESS`）
- `TIP`（エイリアス: `INFO`）
- `IMPORTANT`
- `WARNING`（エイリアス: `WARN`）
- `CAUTION`（エイリアス: `DANGER`）
- `MUST` / `RECOMMEND` / `DONT` / `NEVER`（RFC 2119 に倣った推奨度セット）
- `EXAMPLE`

`NOTE`・`TIP`・`EXAMPLE` は Digital Publishing WAI-ARIA（DPUB-ARIA）の
`doc-notice` / `doc-tip` / `doc-example` ロールを部分的に付与します。

### アイコン

各タイプのタイトル（`<p class="umd-note-title">`）先頭には `ParserOptions.icons`
（`note` / `tip` / `important` / `warning` / `caution` / `must` / `recommend` /
`dont` / `never` / `example` フィールド）のアイコン HTML が挿入されます。CSS の
`content` によるアイコン表示ではなく、この HTML が実際に挿入される点に注意してください
（`packages/reference-css/src/components/note.scss` は配色のみを担当）。

アイコンの既定値・差し替え方法・Iconify スクリプトの埋め込み要否については
[media-tags.mdx の `icons` オプション](media-tags.mdx#icons)を参照してください
（`ParserOptions.icons` は媒体アイコンとノートアイコンの両方をまとめて設定します）。

## Step 6: 高度なUMD機能

- 数式
  - `&math(...)`
  - `@math(...)`
- Popover
  - `&popover(...)`
  - `@popover(...)`
- リスト項目の直後にある、字下げのない表・コード・引用・プラグインは、その項目に含まれる
- タスクリスト拡張（`[-]` の indeterminate）
- カスタムリンク属性（`{#id .class}`）

## 実装の主担当

- `crates/umd-core/src/standard.rs`（標準プラグインと糖衣構文）
- `crates/umd-core/src/decoration.rs`（色・サイズ・配置）
- `crates/umd-core/src/syntax/block.rs`
- `crates/umd-core/src/render.rs`

## 主なテスト

- `crates/umd-core/tests/adr.rs`
- `crates/umd-core/tests/rendering_integration.rs`
- `crates/umd-core/tests/conflict_resolution.rs`
- `crates/umd-core/tests/test_semantic_integration.rs`
- `crates/umd-core/examples/test_reference_css.rs`

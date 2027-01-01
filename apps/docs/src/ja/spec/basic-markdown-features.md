# 基本Markdown機能

**最終更新**: 2027年1月1日

Universal Markdown が提供する基本 Markdown 機能の実装一覧です。

強調などのインライン記法は標準プラグインの省略形です（[plugin-system.md](plugin-system.md)）。
字下げによるコードブロックとHTMLタグには対応していません。

## 対応範囲

- ATX 見出し (`#` から `######`)
- 段落・改行
- リスト（順序あり/なし）
- 強調（`*text*` → `<em>`, `**text**` → `<strong>`）
- リンク・画像（リンク先に空白を書ける。`[a](/my page)` → `/my%20page`）
- 明示的自動リンク（`<https://...>`）
- GFM テーブル
- GFM タスクリスト
- GFM 取り消し線（`~~...~~`）

> [!NOTE]
> 標準CommonMarkでは `__text__` も `**text**` と同じ `<strong>` になりますが、
> UMDでは「複数の書き方に同じ意味を持たせない」という設計方針により
> `__text__` をDiscord風の下線（`<u>`）専用構文として再定義しています。
> 詳細は [architecture.md の設計方針](../guide/architecture.md#設計方針)を参照してください。

## 見出しアンカー

見出し行の末尾に `{#custom-id}` を書くと、そのアンカーIDを固定できます。
`id` は見出しタグ（`<h1>`〜`<h6>`）自身の属性として付与されます。

- `{#custom-id}` を指定した場合、ページ側の要素と衝突しないように `h-` を付けて出力します。文書内のリンク
  `[text](#custom-id)` も自動で対応します。重複してもパーサーはエラーにしません
- 未指定の見出しは `h{レベル}-{通し番号}` になります

```text
Input:  # 見出し１
        ## 見出し２
        ### アンカーつき見出し {#anchor}
        ## 見出し３

Output: <h1 id="h1-1">見出し１</h1>
        <h2 id="h2-2">見出し２</h2>
        <h3 id="h-anchor">アンカーつき見出し</h3>
        <h2 id="h2-4">見出し３</h2>
```

- ID として使える文字は、文字（日本語を含む）・数字・`_`・`-`
- 詳細・制約は [runtime-features.md のカスタムヘッダーID](../guide/runtime-features.md#カスタムヘッダーid)を参照

## コードブロック拡張

コードブロックの詳細は以下を参照してください。

- [../guide/code-block-extensions.md](../guide/code-block-extensions.md)

主な機能:

- `language-*` クラスのパススルー（シンタックスハイライトやMermaid/GeoJSON等のレンダリングはホストアプリケーションの責務）
- `lang:filename` 形式のファイル名付きコードブロック
- インラインコードのカラーサンプル

## 実装の主担当

- `crates/umd-core/src/syntax/block.rs`、`crates/umd-core/src/syntax/inline.rs`
- `crates/umd-core/src/render.rs`
- `crates/umd-core/src/code.rs`（コードブロックとカラーサンプル）

## 主なテスト

- `crates/umd-core/tests/commonmark.rs`
- `crates/umd-core/tests/rendering_integration.rs`
- `crates/umd-core/examples/test_output.rs`
- `crates/umd-core/examples/code_block_extensions.rs`

# アーキテクチャドキュメント

**最終更新**: 2027年1月1日

Universal Markdownの技術アーキテクチャとシステム設計を記載しています。

## 目次

- [システム概要](#システム概要)
- [3層アーキテクチャ（遅延レンダリングモデル）](#3層アーキテクチャ遅延レンダリングモデル)
- [処理フロー](#処理フロー)
- [主要コンポーネント](#主要コンポーネント)
- [開発者向けガイド](#開発者向けガイド)
- [構文優先順位ポリシー](#構文優先順位ポリシー)
- [セキュリティ方針](#セキュリティ方針)

---

## システム概要

Universal Markdownは、プラグイン構文を土台とするマークアップ言語のRust製パーサーです。
Markdownの記法は、標準プラグインのショートハンド（糖衣構文）として扱います。
たとえば `**text**` は `&strong(){text};` の省略形で、両者は同じ処理を通り、同じHTMLになります。
設計判断の記録は [adr.md](adr.md) にあります。

### 設計方針

1. **糖衣構文**: Markdown記法は標準プラグインの省略形とする。CommonMarkとの完全な互換は目標にしない
2. **セキュリティ優先**: HTML直接入力を禁止、全てのユーザー入力をエスケープ
3. **拡張性**: プラグインシステムによる機能拡張が可能
4. **セマンティックHTML**: アクセシビリティとSEOを考慮したHTML出力
5. **表記の一意性**: 複数の書き方に同じ意味を持たせない。標準Markdownでは
   `**text**` と `__text__` はどちらも `<strong>` に変換されるが、UMDでは
   両者を明確に区別し、`**text**` は強調 (`<strong>`)、`__text__` は
   Discord風の下線 (`<u>`) として扱う。同じ意味を表す構文を複数用意すると
   利用者・実装者双方の判断コストが増え、パーサーの優先順位ルールも複雑化
   するため、UMD独自構文を追加する際は既存の構文と意味が重複しないように
   設計する（詳細は[構文優先順位ポリシー](#構文優先順位ポリシー)を参照）。

### 技術スタック

- **言語**: Rust (Edition 2024)
- **パーサー**: 自前実装（外部のMarkdownパーサーや正規表現は使わない）
- **数式**: math-core（LaTeX → MathML）
- **WASM対応**: wasm-bindgen

---

## 3層アーキテクチャ（遅延レンダリングモデル）

umd-core は「**コアはプラグインの意味を知る必要がない**」という原則に基づき、処理を3層に分離する **遅延レンダリング（Deferred Rendering）** パターンを採用しています。

```mermaid
flowchart TD
    IN["📄 UMDソース\n（マークアップ入力）"]

    subgraph L1["Layer 1 — umd-core（Rust / WASM）"]
        P1["CommonMark + UMD標準構文パーサー"]
        P2["標準 HTML 出力"]
        P3["&lt;template&gt; / &lt;data&gt;\nプレースホルダー出力"]
    end

    subgraph L2["Layer 2 — ホストアプリ（消費側）"]
        P4["プラグイン解釈・展開\n（ドメイン固有処理）"]
    end

    subgraph L3["Layer 3 — フロントエンド（消費側）"]
        P5["umd-* CSS クラス適用\nクライアントサイド処理"]
    end

    OUT["🖥️ 最終表示"]

    IN --> P1
    P1 --> P2
    P1 --> P3
    P2 --> P4
    P3 --> P4
    P4 --> P5
    P5 --> OUT
```

### 各層の責務

| 層 | 担当 | 責務の範囲 |
|----|------|------------|
| **Layer 1: umd-core** | このリポジトリ | CommonMark + UMD標準構文のパース。プラグイン構文を `<template>`/`<data>` タグに変換して出力する。プラグインの「意味」は関知しない |
| **Layer 2: ホストアプリ** | 利用側 | `<template>`/`<data>` タグを解釈し、実際のHTMLへ展開する。ドメイン固有のプラグインをここで実装する |
| **Layer 3: フロントエンド** | 利用側 | `umd-*` CSSクラスの適用、クライアントサイドのインタラクション処理 |

### コアに含めるかどうかの判断基準

**コアに含める**: CommonMark仕様に準拠した構文、またはUMDがすべてのユースケースで標準化するインライン/ブロック構文

**ホスト/フロントエンドの責務**: ドメイン固有の処理、プラグインの具体的な意味解釈、ビジュアル表現の詳細

迷ったときの指針：「その構文の意味が *誰がUMDを使っているか* によって変わるなら、コアの外に置く」

### `<template>`/`<data>` プレースホルダー

umd-core がパース時に意味を解決できないプラグイン構文は、`<template>` または `<data>` タグとして出力されます。

```html
<!-- 入力: &myplugin(arg){content} -->
<!-- umd-core の出力: -->
<template class="umd-plugin umd-plugin-inline umd-plugin-myplugin"><data value="0">arg</data>content</template>
```

これにより：

- ホストがプラグインを実装していなくても**ページが破損しない**（ブラウザはタグを無視する）
- コアを変更せずにホスト固有のレンダリングを実現できる
- フロントエンドのみで完結するプラグインも実装可能

### PukiWiki との設計上の違い

PukiWikiはプラグインがHTMLを直接生成する（コア本体にPHPコードを挿入する）モデルでした。umd-coreはこれを逆転させ、プラグインの実装をコアの外に追い出し、意味的に中立なプレースホルダーを介して通信します。

| | PukiWiki | umd-core |
|--|----------|----------|
| プラグインの実装場所 | コア本体（PHP直挿入） | ホスト/フロントエンド |
| プラグインのHTML生成 | プラグイン自身が行う | ホストがプレースホルダーを解釈して行う |
| コアが知ること | プラグインの意味・出力形式 | プラグインの存在のみ（意味は関知しない） |
| 未実装プラグイン時 | エラーまたは空出力 | プレースホルダーが残るだけ（ページ破損なし） |

---

## 処理フロー

```text
入力
  ↓
フロントマターの分離        frontmatter.rs
  ↓
禁止文字とコメントの除去    syntax/source.rs
  ↓
ブロックの解析              syntax/block.rs, syntax/table.rs
  ↓
インラインの解析            syntax/inline.rs
  ↓
HTMLの出力                  render.rs
  ↓
HTML + フロントマター + 脚注
```

- 解析は構文木を作り、HTMLの生成後に文字列を置換する処理はありません。入力の文字は必ず出力時にエスケープされます。
- 「どこで閉じるか」は、コンテナごとに一度だけ走査して作る対応表（`syntax/scan.rs`、インラインは `Pairs`）で調べます。閉じ忘れが大量にあっても、処理時間は入力の長さにほぼ比例します。
- コードブロックとインラインコードは、他のどの構文よりも優先されます。

## 主要コンポーネント

すべて `crates/umd-core/src/` にあります。

| ファイル | 役割 |
| -------- | ---- |
| `lib.rs` | 公開API（`parse`、`parse_with_frontmatter`、WASMの `parse`） |
| `parser.rs` | `ParserOptions`、`Icons`、`parse_to_html` |
| `standard.rs` | 標準プラグインの一覧とHTMLへの変換、糖衣構文の対応表（`shorthand`） |
| `decoration.rs` | 色・サイズ・配置の語彙。プラグイン、行頭の装飾、表のセルで共有する |
| `syntax/args.rs` | プラグインの引数の文法 |
| `syntax/scan.rs` | コードブロックと `{{ }}`、`:::` の対応表 |
| `syntax/block.rs` | ブロックの解析。リンク参照・脚注の定義もここで集める |
| `syntax/table.rs` | GFM表とUMD表 |
| `syntax/inline.rs` | インラインの解析 |
| `syntax/source.rs` | 禁止文字とコメントの除去 |
| `render.rs` | HTMLの出力、見出しIDと脚注の採番 |
| `code.rs` / `media.rs` | コードブロックとメディアの出力 |
| `url.rs` / `sanitizer.rs` / `html.rs` | リンク先の解決、スキームと文字の検査、エスケープ |

## 構文優先順位ポリシー

### 競合時の解決ルール

複数の構文が競合する場合、以下の優先順位で解決します。

#### 1. コード

コードブロックとインラインコードが最優先で、中身は変換しません。

#### 2. 強調表現

`*em*` と `**strong**` は意味を持つタグ（`<em>`、`<strong>`）、`'''italic'''` と `''bold''` は
見た目のタグ（`<i>`、`<b>`）になります。`__text__` は `<strong>` ではなく下線（`<u>`）です。

強調の区切りは、プラグインやリンクの境界をまたいで組になりません。

#### 3. 取り消し線

- **両スタイルサポート（共存）**:
  - Markdown/GFM: `~~text~~` → `<del>text</del>` (削除された内容)
  - UMD: `%%text%%` → `<s>text</s>` (正確でなくなった内容)
- **構文が明確に異なるため矛盾なし**

#### 4. リストマーカー

`-` `*` `+` は順序なしリスト、`1.` `1)` は順序付きリストです。

#### 5. 水平線

`---`、`***`、`___`（3文字以上）。段落の直後の `---` は見出しの下線です。

#### 6. テーブル

2行目が区切り行で、UMD固有の記法（`|>`、`|^`、セルの装飾）がなければGFM表、それ以外はUMD表です。
行頭の `||text||` は表ではなくスポイラーです。

#### 7. プラグイン構文と@mention

`@function()` は括弧が必須です。`@username` は文字として扱います。

### Markdown仕様との矛盾箇所まとめ

| UMD構文       | Markdown構文        | 矛盾度 | 解決策                   |
| ------------- | ------------------- | ------ | ------------------------ |
| `'''text'''`  | `***text***`        | 中     | 3連続クォートを優先検出  |
| `__text__`    | `__text__` (強調)   | 低     | `<u>`に意味を固定        |
| `COLOR(...):` | `: definition`      | 低     | 大文字キーワードで判別   |
| `%%text%%`    | `~~text~~`          | 低     | 異なる構文で明確に区別   |
| `@function()` | `@mention`          | 低     | 括弧の有無で区別         |

---

## 開発者向けガイド

このセクションはAIエージェントおよび開発者向けの実装ハンドブックです。

### ドキュメント駆動型開発

**原則**: 実装前に仕様を文書化し、テストと仕様の一貫性を保つ

#### ワークフロー

1. `PLAN.md` を読んで実装対象のタスクを理解
2. 新しいルール（タグ使法等）が生じた場合は、`apps/docs/src/ja/` に新規文書を作成するか、既存文書を更新
3. **実装完了の定義**: コードが書かれ、テストがパスし、仕様が `apps/docs/src/ja/` に更新されたとき

#### ドキュメント管理

- `PLAN.md` には未完了の作業だけを書き、終わった項目は `CHANGELOG.md` に移す
- 複数のAIエージェント（Gemini, Grok等）での理解を想定した明確な文書を作成

### 何をどこで変更するか

| 変更内容 | ファイル |
| -------- | -------- |
| 標準プラグイン・糖衣構文の追加 | `standard.rs`（糖衣は `shorthand` に1行足し、区切り文字を `inline.rs` に足す） |
| 色・サイズ・配置 | `decoration.rs`、既定値は `parser.rs` |
| ブロック構文 | `syntax/block.rs`、出力は `render.rs` |
| 表 | `syntax/table.rs` |
| メディア | `media.rs` |

仕様のテストは `crates/umd-core/tests/adr.rs` にあり、ADRのケース番号（T01など）と対応しています。
`language-*` クラスを使ったハイライトや図の描画は、ホストの責務です（[コードブロック仕様](../spec/code-block-specification.md)）。

### プロジェクト固有の規約

#### 解析の原則

- HTMLを生成したあとに、文字列の検索や置換で直さない。構文木で扱う。
- 閉じ位置を行や文字ごとに先読みしない。対応表を使い、処理時間を線形に保つ（`adr.rs` の T29 が検出する）。

#### CSS カラー変数の記述規約

- **ドキュメント/サンプルCSS**: 意味付きシステムカラー（`--umd-color-primary`, `--umd-color-success` など）は使用しない
- **推奨**: 用途に依存しないパレット系トークン（`--umd-color-blue`, `--umd-color-cyan` など）を使用する
- **理由**: 同じ色でも「意味（semantic）」と「色相（palette）」を分離し、設計意図の衝突を避ける
- **例外**: 意味づけ自体が仕様である場合（例: `> ![NOTE]` 系、`COLOR(primary):`、バッジ用途）はこの限りではない

### ビルド・テスト・デバッグワークフロー

#### ローカルCI実行

```bash
cargo build --verbose && cargo test --verbose
```

`.github/workflows/rust.yml` に合わせた本番環境相当の実行。

#### 高速検証（開発中）

```bash
# 特定テストファイルのみ実行
cargo test --test adr
cargo test --test rendering_integration

# 特定モジュールのテストを実行
cargo test syntax::table
```

#### WASMビルド

```bash
pnpm run build      # リリースビルド
pnpm run build:dev  # 開発ビルド
# 出力: packages/universal-markdown/dist/
# 要件: wasm-pack ツールチェーン
```

#### 手動デバッグ例実行

```bash
cargo run --example test_plugin_extended
cargo run --example test_table_colspan
```

`crates/umd-core/examples/` フォルダのサンプルで機能を素早く検証。

## セキュリティ方針

### HTML入力制限

**原則**: 直接HTML入力は**完全禁止**

HTMLタグに対応する構文はなく、`<` は常に文字として出力されます。HTMLの文字参照（`&nbsp;` など）は解釈します。

標準外プラグインの中身はエスケープした文字として `<template>` に入ります。ホストがそこからHTMLを作る場合、
その安全性はホストの責任です。

### 入力全体に対する不可視文字・制御文字除去

疑わしい不可視文字と制御文字を、コードブロックの中も含めて除去する。
`ParserOptions.allow_bidi_in_code_blocks` を有効にすると、コードブロックの中のBiDi制御文字とASCII制御文字は残る
（その場合の安全性はホストの責任）。

対象文字:

- `U+200B` (Zero Width Space)
- `U+200C` (Zero Width Non-Joiner)
- `U+200D` (Zero Width Joiner)
- `U+FEFF` (Zero Width No-Break Space / BOM)
- `U+3164` (Hangul Filler)
- `U+0000`-`U+001F`（タブと改行を除く）、`U+007F`
- `U+061C`、`U+200E`、`U+200F` (ALM, LRM, RLM)
- `U+202A`-`U+202E` (LRE, RLE, PDF, LRO, RLO)
- `U+2066`-`U+2069` (LRI, RLI, FSI, PDI)

BiDi方向制御が必要なケースでは、不可視制御文字を直接入力せず、
UMD記法の `&bdi(ltr){content};`（必要に応じて `ltr` / `rtl`）を使用する。

※ 許可する空白は半角スペース（`U+0020`）と全角スペース（`U+3000`）のみ。

### URL Sanitization

- スキームは小文字にそろえてから判定する。
- `javascript:` と `vbscript:` は常に拒否する。
- `data:`、`blob:`、`file:` は既定で拒否し、`ParserOptions.allowed_schemes` で許可できる。
- それ以外のスキームと相対パスは許可する。
- 拒否したリンクはリンクとして認識せず、元の記述を文字として出力する。

#### ホモグラフ（IDN）警告

`http` / `https` のリンクのホストが、非ASCII文字または `xn--` を含む場合、`class="umd-idn-warning-link"` を付ける。
リンクは無効にしない。表示はCSSで決める（リファレンスCSSは警告記号を付ける）。

---

## パフォーマンス考慮事項

### 実測

リリースビルド（`opt-level = "z"`）のネイティブ実行で、見出し・表・プラグインを含む合成文書の処理時間は
5.3MBで約0.4秒でした（Apple Silicon、2027年1月）。時間は入力の長さに比例します。
入力サイズの上限はコアにはなく、必要ならホストが設けます。

---

## テスト戦略

### テストカテゴリ

固定の件数は変動しやすいため、この文書ではカテゴリのみ管理します。

1. **Unit Tests**: 各モジュールの個別機能テスト
2. **Integration Tests**: CSS クラス統合・構文競合・セマンティックHTML検証
3. **ADR Tests**: 設計判断の記録にあるケース（`tests/adr.rs`）
4. **CommonMark Tests**: 基本的なMarkdown記法が期待どおりに出力されるかのテスト（CommonMark互換は目標にしない）
5. **Doctests**: ドキュメント内サンプルコードの整合チェック

---

## 将来の拡張計画

将来計画は以下の一次ドキュメントに集約します。

- 未実装/提案: [planned-features.mdx](planned-features.mdx)
- 実装計画・優先順位: [PLAN.md](https://github.com/logue/umd-core/blob/master/PLAN.md)

---

## 参考リソース

- **PHP実装**: [logue/LukiWiki](https://github.com/logue/LukiWiki/tree/master/app/LukiWiki)
- **仕様書**: [LukiWiki rules](https://github.com/logue/LukiWiki-core/blob/master/docs/rules.md)
- **CommonMark仕様**: [spec.commonmark.org](https://spec.commonmark.org/)
- **GFM仕様**: [GitHub Flavored Markdown](https://github.github.com/gfm/)
---

## ライセンス

Apache License 2.0

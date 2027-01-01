# Universal Markdown (UMD) 実装プラン

**プロジェクト概要**: Markdownを超える次世代マークアップ言語。CommonMark仕様テスト 75%+ パス、セマンティックHTML、拡張可能なプラグインシステム提供。

**作成日**: 2026年1月23日  
**最終更新**: 2026年10月22日  
**Rustバージョン**: 1.99.1 (Edition 2024)  
**ライセンス**: Apache-2.0

### 主要ライブラリ

| ライブラリ   | バージョン | 用途                    |
| ------------ | ---------- | ----------------------- |
| ammonia      | 4.1        | HTML サニタイズ         |
| comrak       | 0.55       | Markdown パーサー (GFM) |
| math-core    | 0.9        | LaTeX to MathML 変換    |
| maud         | 0.27       | 型安全 HTML 生成        |
| regex        | 1.13       | パターンマッチング      |
| wasm-bindgen | 0.3        | WASM バインディング     |

---

## ドキュメント構成

このPLAN.mdは**実装状況とロードマップ**を記載しています。詳細は以下を参照：

- **[apps/docs/src/ja/index.md](apps/docs/src/ja/index.md)** - ドキュメント索引（入口）
- **[apps/docs/src/ja/guide/architecture.md](apps/docs/src/ja/guide/architecture.md)** - システムアーキテクチャ、開発者ガイド、技術設計
- **[apps/docs/src/ja/guide/implemented-features.md](apps/docs/src/ja/guide/implemented-features.md)** - 実装済み機能の完全リファレンス
- **[apps/docs/src/ja/guide/planned-features.md](apps/docs/src/ja/guide/planned-features.md)** - 実装予定機能の詳細仕様
- **[apps/docs/src/ja/guide/adr.md](apps/docs/src/ja/guide/adr.md)** - システムや設計における重要な意思決定とその背景（「なぜその技術を選んだのか」）
- **[README.md](README.md)** - プロジェクト概要とユーザー向けドキュメント

---

## プロジェクト現状サマリー

### ✅ 達成済み

- ✅ ビルドスクリプトのメタデータ正規化処理を改善
- ✅ ドキュメントを最新の状態に更新
- ✅ CommonMark 75%+ 準拠達成
- ✅ リファレンスCSS実装（Bootstrap依存を除去）
- ✅ セマンティックHTML生成
- ✅ メディア自動検出（動画・音声・画像・ダウンロード）
- ✅ プラグインシステム（インライン & ブロック型）
- ✅ テーブル拡張（セル連結、配置、装飾）
- ✅ UMD独自構文全体実装
- ✅ 数式サポート（`&math(...)` / `@math(...)`）
- ✅ ポップオーバー（`&popover` / `@popover`）
- ✅ インラインコード色サンプル（HEX/RGB/RGBA/HSL/HSLA）
- ✅ セキュリティ対策完備（XSS/URL sanitization）
- ✅ ブロック型プラグイン書式の拡張（`::: 記法`）
- ✅ プラグイン記法（`&`/`@`）のネスト・保護処理をバランス括弧スキャン方式に刷新（2026年9月。ネスト時のマーカー破損・引数中の`)`でマッチ失敗するバグを修正。詳細はCHANGELOG.mdと[apps/docs/src/ja/guide/known-issues.md](apps/docs/src/ja/guide/known-issues.md)の「プラグイン構文の深いネスト・content/argsの扱い」参照）

### 🚧 進行中

- 🚧 WASM サイズ最適化と配布改善

### 🔮 計画中

- ✅ Bootstrap依存の削減（CSS Layerの活用による脱Bootstrap化）
- ✅ リファレンスCSS提供（スタイル定義の標準化）
- ✅ syntect・mermaid-rs-rendererのcoreからの分離（2026年9月、host責務化。詳細はCHANGELOG.md）
- 🔮 テンプレートエンジン機能の検討と仕様策定（拡張子 `.umdt`） — フットノート対応の検討で判明した問題（comrakの単一パス外で処理される断片は、IDの採番・共有ができずページ内で衝突しうる）はテンプレートエンジンにもそのまま当てはまる。テンプレート由来の出力では、脚注アンカー・見出しアンカーIDのような自動採番IDを最初から出力しない設計にしておくのが妥当（同じテンプレートが1ページに複数回展開されるとID衝突するため）
- 🔮 バイナリアセット同梱パッケージ形式（拡張子 `.umdx`）の検討
- 🔮 テキスト装飾記法の追加（`^^` / `~~` / `==` / `&outline()`）
- 🔮 挿入・削除記法（`{+ +}` / `{- -}`）の追加
- 🔮 パーサーレベルの定義（チャット運用時、コメント運用時、ドキュメント作成時）
- 🔮 色パレットのカスタマイズ対応（配列によるオーバーライド） — デフォルトは現行のBootstrap6風16色パレット（`decoration_values.rs`の`COLOR_NAMES`）。配列で色名一覧を上書きできるようにし、Tailwind・Material Design風の色名指定も可能にする。HEX指定は現状通りオプション（`allow_hex_colors`）のままとし、UMDとしては非推奨
- 🔮 リンクの `integrity` 属性対応（SRI） — 画像/メディア側（`![alt](url){sha256-...}`）は実装済み（[apps/docs/src/ja/spec/media-tags.md](apps/docs/src/ja/spec/media-tags.md)参照）。通常リンク（`[text](url)`）への同構文の適用は未実装で、現状の`{}`解析はレンダリング後の`<img>`タグに対する正規表現後処理のため、リンク側への適用にはAST操作ベースへの作り直しに近い規模の変更が必要
- 🔮 フロントマターのTSON対応（区切り文字 `***`）
- 🔮 ボトムマター仕様策定
- 🔮 AAプラグイン（決め打ちフォント指定によるアスキーアート表示、例: MS Pゴシック）— 文字幅依存が強くリファレンスCSS/コアの責務にできないためプラグインとして分離
- ⏸️（現時点では対応しない） プラグイン構文内の脚注参照（`&color(){content[^1]};`等） — 制限事項として[apps/docs/src/ja/guide/known-issues.md](apps/docs/src/ja/guide/known-issues.md)に明記済み。comrakの単一パス制約に起因する問題で、comrakへのパッチに近い実装コストが必要なため今は見送り。長期的にcomrak依存を外す/forkする実装に移行する際に再評価する。理由・検討経緯は下記「標準インラインプラグインのcontentへのMarkdown解釈適用」を参照
- 🐛（既知の問題・未修正） カスタムヘッダーID（`# Title {#custom-id}`）の実装が設計意図と異なる — `crates/umd-core/src/extensions/conflict_resolver.rs` のID注入処理は、(1) `id`を`<hN>`タグ自体ではなく別途挿入する空の`<a>`要素に付与、(2) ユーザー指定IDにも常に`h-`プレフィックスを付与（本来は自動採番時のみのはず）、(3) 見出し内にインライン記法（`**強調**`・リンク等）があると正規表現がマッチせずアンカー自体が失われる、(4) その際「マッチ回数」を見出し番号カウンターに使っているため後続見出しの採番までずれる、という4つの問題を抱える。詳細・回避策は[apps/docs/src/ja/guide/known-issues.md](apps/docs/src/ja/guide/known-issues.md)の「見出しID処理が設計意図と異なる」を参照。根本修正には id を `<hN>` タグ自体に注入する実装への変更、カスタムID時のプレフィックス省略、見出しカウンターの出現順ベース化が必要
- 🔮 標準インラインプラグインのcontentへのMarkdown解釈適用（長期課題） — `&color(red){text**bold**here};`のような入力で、現状`content`はcomrakのインライン解析を一切通らず生テキストとして展開されるため、太字・斜体・リンク・脚注参照等が機能しない。本来は`**text**`の派生として同様に振る舞うことが望ましいが、解決には現行の「テキストマーカーで保護→文字列置換で復元」という設計をAST操作ベースへ作り直す規模の変更が必要（comrakへのパッチに近い実装コストが見込まれ、費用対効果が低いため現時点では着手しない）。詳細・具体例は[apps/docs/src/ja/guide/known-issues.md](apps/docs/src/ja/guide/known-issues.md)の「プラグイン構文の深いネスト・content/argsの扱い」参照（2026年9月のネスト破損バグ修正とは別の、独立した制限）
- 🔮 `expand()`二次スイープの正規表現も「最初の閉じ括弧で止まる」設計のままで、2段以上content内にネストした標準プラグインは完全には展開されない（長期課題） — 上記のバランス括弧スキャン方式への刷新は`protect_inline_plugins`/`protect_block_plugins`（保護フェーズ）のみが対象で、`inline.rs`の二次スイープ（`prepare`/`expand`、1段ネストのみ救済する仕組み）自身が使う`INLINE_COLOR`等の個別正規表現は今回の修正対象に含めていない。2026年9月の修正でマーカー破損（出力自体の壊れ）は解消したが、2段以上ネストした場合は内側の`&function(...)...;`が実HTMLに展開されず生テキストのまま残る、という形で制限が残る（詳細は上記docs/known-issues.mdの同項目参照）。ブロックプラグインには二次スイープの仕組み自体がないため、`{{content}}`内のネストは常にこの状態。根本解決は上記のAST操作ベースの再設計と合わせて行うのが妥当

---

## テキスト装飾記法

### 概要（テキスト装飾）

CommonMark の `~~strikethrough~~` を廃止し、テキスト装飾記法を再設計します。各記号がCSS `text-decoration` の値に1対1で対応する「文法の直交性」を重視した設計です。

| 記法         | 出力要素                           | CSS                                   | 備考                                   |
| ------------ | ---------------------------------- | ------------------------------------- | -------------------------------------- |
| `__text__`   | `<u>`                              | `text-decoration: underline`          | Discord互換                            |
| `^^text^^`   | `<span class="umd-overline">`      | `text-decoration: overline`           | `^`は「上」のニーモニック、ASCII範囲内 |
| `~~text~~`   | `<span class="umd-wavy">`          | `text-decoration: underline wavy`     | `~~`の形が波線に対応                   |
| `==text==`   | `<span class="umd-overunderline">` | `text-decoration: underline overline` | 上下ライン                             |
| `{- text -}` | `<del>`                            | ブラウザデフォルト                    | diff記法の`-`に対応、スペース必須      |

> ⚠️ CommonMarkの `~~strikethrough~~` との非互換あり。UMDは意図的にこの仕様を変更しています。

### 袋文字プラグイン（`&outline()`）

背景色変更の代替として、より視覚的に目立つテキスト装飾手段を提供します。

```umd
&outline(){text}                 ← デフォルト（白文字・黒縁）
&outline(red){text}              ← fill=red、stroke=デフォルト
&outline(white, blue){text}      ← fill=white、stroke=blue
```

**パラメータ**:

- `fill`（第1引数）: 文字の塗り色。デフォルト = `--umd-body-bg`（背景色）
- `stroke`（第2引数）: 輪郭色。デフォルト = `--umd-body-color`（前景色）

**実装**: `-webkit-text-stroke` + `paint-order: stroke fill`（`text-shadow` 多重描画は使用しない）

```html
<!-- &outline(){text} -->
<span class="umd-outline">text</span>

<!-- &outline(white, blue){text} -->
<span
  class="umd-outline"
  style="--umd-outline-fill: white; --umd-outline-stroke: blue;"
  >text</span
>
```

### 実装計画（テキスト装飾）

- [ ] `^^`、`~~`（波線）、`==` の字句解析・構文解析実装
- [ ] 対応CSSクラスの生成（`umd-overline` / `umd-wavy` / `umd-overunderline`）
- [ ] `&outline()` プラグイン実装（CSS変数インライン注入）
- [x] `components/outline.scss` 追加済み
- [ ] テスト suite 追加
- [ ] ドキュメント更新

---

## 挿入・削除記法仕様（`{+ +}` / `{- -}`）

### 概要（挿入・削除記法）

`<ins>` / `<del>` に対応するインライン記法を追加します。

```umd
{+ 追加されたテキスト +}
{- 削除されたテキスト -}
```

### 基本ルール（挿入・削除記法）

1. **挿入**: `{+ text +}` → `<ins>text</ins>`
2. **削除**: `{- text -}` → `<del>text</del>`
3. **区切り記号に隣接する半角スペースは必須**: `{+`/`{-` の直後、および `+}`/`-}`
   の直前に半角スペースが1つ必要。スペースがない表記（例: `{+hoge+}`、
   `{-hoge-}`）は本記法として処理せず、プレーンテキストのまま出力する。
4. **前後スペースの除去**: 変換後のHTMLには区切り記号に隣接する1つのスペース
   を含めない（例: `{- bar -}` → `<del>bar</del>`）。テキスト内部の空白は
   そのまま保持する。
5. インライン記法（`&function;` 系と同様、複数行content や入れ子には対応しない）

### 実装計画（挿入・削除記法）

- [ ] `{+ +}` / `{- -}` の字句解析・構文解析実装
- [ ] 前後スペース必須ルールのバリデーション実装
- [ ] 既存のインライン装飾・プラグイン記法（`{id class}` 属性記法や `{{ }}`
      ブロックプラグインマーカー）との衝突確認
- [ ] テスト suite 追加
- [ ] ドキュメント更新

## パーサーレベルの定義

### 概要

利用コンテキストに応じて、許容する構文の幅を分けるための考え方です。

- Chat
- Comment（フォーラムや記事のコメント欄など）
- Document（フル仕様）

### 現状の前提

現時点で実装しているコードには、このレベルの概念はまだ存在しておらず、表の意味では「Document」として扱います。

### 基本ルール

| 機能                            | Chat | Comment | Document |
| ------------------------------- | ---- | ------- | -------- |
| 太字・斜体・取り消し線          | ✅   | ✅      | ✅       |
| 下線（`__`）                    | ✅   | ✅      | ✅       |
| スポイラー                      | ✅   | ✅      | ✅       |
| コードブロック                  | ✅   | ✅      | ✅       |
| メンション（`@user`）           | ✅   | ✅      | ✅       |
| 文字色（プリセットカラーのみ）  | ✅   | ✅      | ✅       |
| 数式（`&math();`）              | ❌   | ✅      | ✅       |
| 文字色（HEXによる指定）         | ❌   | ❌      | ✅       |
| テーブル（Markdown）            | ❌   | ✅      | ✅       |
| Mermaid                         | ❌   | ✅      | ✅       |
| コメント（`//`等）              | ❌   | ❌      | ✅       |
| 文字サイズ                      | ❌   | ❌      | ✅       |
| レイアウト（`START:`/`END:`等） | ❌   | ❌      | ✅       |
| テーブル（PukiWiki形式）        | ❌   | ❌      | ✅       |
| ブロックプラグイン              | ❌   | ❌      | ✅       |

### 検討事項

- 色の仕様はレベルとは関係なく、オプションでプリセットカラー（umd パレット色）だけを許可する方針で確定。パレット自体を配列でオーバーライド可能にする仕様は下記「色パレットのカスタマイズ（配列によるオーバーライド）」を参照。HEX・RGBA・HSL などの直接指定は既存の`allow_hex_colors`同様オプション扱いとし、UMDとしては非推奨。
- 文字サイズは `&size(xs/sm/lg/xl){text}` の記法で確定。CSSキーワード値（`x-small` / `small` / `large` / `x-large`）のみ使用し、ピクセル指定はオプション（デフォルト無効）。
- 標準プラグイン以外のプラグイン使用可否は、このライブラリを使用するホストプログラムの責務とし、このレベルには定義を含めません。

---

## 色パレットのカスタマイズ（配列によるオーバーライド）

### 概要（色パレットのカスタマイズ）

`COLOR()`/`&color()`（およびテーブルのセル装飾）が受け付ける色名の一覧を、配列で上書きできるようにする仕様です。デフォルト値は現行のBootstrap6風16色パレット（`blue`/`indigo`/`violet`/`purple`/`pink`/`red`/`orange`/`amber`/`yellow`/`lime`/`green`/`teal`/`cyan`/`brown`/`gray`/`pewter`、`decoration_values.rs`の`COLOR_NAMES`）のままとしつつ、ホスト側で配列を差し替えることでTailwind風（`sky`/`emerald`/`rose`/`slate`など）やMaterial Design風（`deep-orange`/`blue-grey`など）の色名指定も可能にします。

コア（Rust実装）は色名を`umd-color-<name>`/`umd-bg-<name>`のようなクラス名として通すだけで、実際の色値（RGB/HSLなど）は関知しません（[AGENTS.md](AGENTS.md)の「コアはプラグインの意味を知らなくてよい」という設計方針と同じで、パレット差し替え機能があっても色の意味づけは常にホスト側のCSSの責務のままです）。

### 基本ルール（色パレットのカスタマイズ）

1. デフォルトの色名一覧は現行の16色パレット（Bootstrap6風）を維持する
2. `ParserOptions`（想定）に色名配列のオーバーライド用フィールドを追加し、指定時はデフォルト一覧の代わりにその配列を使用する
3. オーバーライドされた色名も出力クラスは同じ規則（`umd-color-<name>`/`umd-bg-<name>`）に従う。実際の配色（CSS変数・SCSS側の値）は本仕様の対象外（ホスト/フロントエンドの責務）
4. HEX指定（`#rgb`/`#rrggbb`）は現行通り`allow_hex_colors`によるオプトインのまま維持する。UMDとしては名前付きパレット色の使用を推奨し、HEXなど直接指定は非推奨と位置付ける（ドキュメント上に明記する）

### 実装計画（色パレットのカスタマイズ）

- [ ] `ParserOptions`への色名配列オーバーライドフィールド追加
- [ ] `decoration_values.rs`の`COLOR_NAMES`固定配列を差し替え可能な形へリファクタ
- [ ] テーブル`COLOR()`・インライン`&color()`双方で同じオーバーライド設定を共有することの確認
- [ ] デフォルト値（Bootstrap6風16色）のドキュメント明記、HEX非推奨の注記追加
- [ ] テスト suite 追加
- [ ] ドキュメント更新（`apps/docs/src/ja/spec/inline-plugins.md`・`apps/docs/src/ja/spec/table-features.md`）

---

## リンクの `integrity` 属性対応

### 概要（リンクの `integrity` 属性）

Subresource Integrity (SRI) 相当のハッシュ検証を通常リンクにも付与するための属性拡張です。画像・メディア（`![alt](url)`）側は`{}`構文（[apps/docs/src/ja/spec/media-tags.md](apps/docs/src/ja/spec/media-tags.md)参照）で実装済みですが、通常リンク（`[text](url)`）側は未実装です。

```umd
[リンク](url){sha256-x9y8z7...}
```

出力イメージ:

```html
<a href="url" integrity="sha256-x9y8z7...">リンク</a>
```

umd-core自体はハッシュ値の検証を行いません。機密性の高い文書で外部リンクを貼る際に、ホストアプリケーション側で検証できる仕組みを提供することが目的です。

### 基本ルール（リンクの `integrity` 属性）

1. 構文は画像・メディア側と同一とする（`sha256-`/`sha384-`/`sha512-`で始まるトークンを整合性ハッシュとして扱う、[apps/docs/src/ja/spec/media-tags.md](apps/docs/src/ja/spec/media-tags.md)の「拡張パラメータ（`{}`構文）」参照）
2. 複数のハッシュを指定可能（スペース区切りで`integrity`属性へ結合）
3. 出力HTMLでは`integrity`属性としてそのまま付与する。`crossorigin`属性は付与しない（画像・メディア側の実装と同様）
4. 値のフォーマット検証（Base64判定・実際のハッシュ照合）は行わない。あくまでホスト側が検証するための受け渡しに徹する

構文・意味論は画像・メディア側の実装済み仕様に合わせるため確定済み。残る課題は実装方式のみ。

### 実装計画（リンクの `integrity` 属性）

- [ ] 通常リンク（`[text](url)`）向けの`{}`属性パーサ実装 — 現状の画像側実装はレンダリング後の`<img>`タグに対する正規表現後処理のため、コメント保護・プラグイン記法との衝突を避けるにはAST操作ベースへの作り直しに近い規模の変更が必要
- [ ] HTML出力時の`integrity`属性付与
- [ ] テスト suite 追加
- [ ] ドキュメント更新（`apps/docs/src/ja/spec/media-tags.md`もしくは新規ドキュメントへ集約）

---

## フロントマターのTSON対応

### 概要（TSONフロントマター）

型注釈付きJSON（TSON）形式のフロントマターをサポートします。区切り文字は `***` とします。

```umd
***
{
  "id": int 101,
  "name": string "Alice",
  "isActive": bool true
}
***
```

### 基本ルール（TSONフロントマター）

1. 文書先頭の `***` 行から次の `***` 行までをフロントマターとして扱う
2. 中身はTSON形式（キーごとに型名 + 値を明記するJSON類似構文）
3. 既存のYAML/TOML等のフロントマター記法とは別記法として扱う（区切り文字で判別）
4. パース結果はメタデータとしてホスト側に渡す（用途は既存フロントマターと同様）

### 検討事項（TSONフロントマター）

- TSONの正式な文法（対応する型の一覧、配列・ネストオブジェクトの扱い）の確定
- 既存のフロントマター（YAML `---` 等）との共存可否
- 型注釈と実際の値の不一致時のエラーハンドリング

### 実装計画（TSONフロントマター）

- [ ] TSON文法の確定
- [ ] `***` 区切りの検出・パース実装
- [ ] 型注釈の検証ロジック実装
- [ ] テスト suite 追加
- [ ] ドキュメント更新

---

## ボトムマター仕様

### 概要（ボトムマター）

フロントマターのボトム版。文書末尾に付与するメタデータブロックです。現時点ではJSON形式で出力する以外の仕様は未確定です。

### 検討事項（ボトムマター）

- 区切り文字（フロントマターと同じ `***` を使うか、別の記号にするか）
- 記述フォーマット（TSON形式にするか、通常のJSONにするか）
- フロントマターとの併用可否・優先順位
- 用途（ページ末尾のメタ情報、コメント欄への引き渡し情報など）の具体化

### 実装計画（ボトムマター）

- [ ] 仕様策定（区切り文字・フォーマット確定）
- [ ] パーサー実装
- [ ] テスト suite 追加
- [ ] ドキュメント更新

---

## ファイル拡張子の使い分け（`.umd` / `.umdt` / `.umdx`）

### 概要（拡張子）

用途に応じてファイル拡張子を使い分ける案です。UMDパーサー自体は文字列を入力とするため拡張子を直接判定しませんが、エディタやビルドツールがファイルを開かずに種別を判別できるようにするための命名規約です。

- `.umd`: 通常のUMDドキュメント
- `.umdt`: テンプレートエンジンモード（[apps/docs/src/ja/spec/template-engine-spec.md](apps/docs/src/ja/spec/template-engine-spec.md)、フロントマターの`is_template: true`と併用）で使うファイルの命名規約。`.ts`/`.tsx`、`.md`/`.mdx`と同じ「拡張子+1文字」の慣習に合わせ、`.umd`とソート時に隣接するよう`umdt`（`tumd`ではなく）を採用
- `.umdx`: 画像等バイナリアセットを同梱したパッケージ形式（アイデア段階、仕様未確定）。`docx`/`xlsx`/`pptx`同様、ZIPで`.umd`本文とアセットファイルを束ねる形を想定。想定用途はアプリケーション組み込みマニュアルをこのWASMパーサーとWebViewで表示するケースで、コアパーサーの契約（文字列→HTML）自体は変えず、別レイヤー（展開ツール）がZIPを解いて本文だけをパーサーに渡す構成を想定

### 検討事項（拡張子）

- `.umdx`のZIP内部構造（マニフェストの要否、アセット参照方法、フロントマター/ボトムマターでのアセットポインタ定義方法）は未検討
- `.umdt`と`.umdx`の組み合わせ（テンプレート+アセット同梱）の可否
- 拡張子とフロントマター変数（`is_template`等）が食い違う場合の扱い（例: `.umdt`なのに`is_template`未設定）

---

## リファレンスCSS（脱Bootstrap化・完了）

### 概要（リファレンスCSS）

外部フレームワークのユーティリティクラス依存を除去し、CSS Layer（`@layer`）を使ったUMD独自のリファレンスCSSへ移行済みです。

> クラス名の旧→新対応（`d-block` → `umd-block` 等、2026年8月実施済み）は移行完了済みのため本書からは削除。現行のクラス名は [apps/docs/src/ja/guide/architecture.md](apps/docs/src/ja/guide/architecture.md)・[apps/docs/src/ja/spec/umd-extensions.md](apps/docs/src/ja/spec/umd-extensions.md)・[apps/docs/src/ja/spec/table-features.md](apps/docs/src/ja/spec/table-features.md)・[apps/docs/src/ja/spec/media-tags.md](apps/docs/src/ja/spec/media-tags.md)・`scss/` を参照。

### 基本ルール（リファレンスCSS）

1. CSS Layerを用いたリファレンスCSSを新設し、リファレンスCSSとして独立
2. 外部フレームワークのユーティリティクラス名は、UMD独自のプレフィックスへ改名する（例: `d-block` → `umd-block` など）。具体的な命名規則は未定
3. **意味を持たない色指定**（`blue` / `red` / `green` など、標準カラー名）はそのままのクラス名・命名を踏襲する
4. **意味を持つ色指定**（`primary` / `danger` / `success` など、役割に基づく色）はCSSにハードコーディングせず、ホスト側がオプションで実際の色（CSS変数やクラス名）を指定できるようにする
5. **CSS論理プロパティを使用する**（後述）

### CSS 論理プロパティ方針 (リファレンスCSS)

UMD が出力する HTML および提供する CSS は、物理的な方向指定（`left` / `right`）を使用せず、**CSS 論理プロパティ**（CSS Logical Properties & Values）を使用します。

これにより以下を担保します：

- **RTL 言語**（アラビア語・ヘブライ語等）: `dir="rtl"` を付けるだけで `start`/`end` が自動反転する
- **縦書き**（`writing-mode: vertical-rl`）: `inline`/`block` の軸が入れ替わっても崩れない

主な対応表：

| 物理プロパティ（使用禁止） | 論理プロパティ（使用すること） |
| -------------------------- | ------------------------------ |
| `text-align: left/right`   | `text-align: start/end`        |
| `margin-left/right`        | `margin-inline-start/end`      |
| `padding-left/right`       | `padding-inline-start/end`     |
| `border-left/right`        | `border-inline-start/end`      |
| `left/right`（position）   | `inset-inline-start/end`       |
| `top/bottom`               | `inset-block-start/end`        |
| `width/height`             | `inline-size/block-size`       |
| `float: left/right`        | `float: inline-start/end`      |

UMD 文法上の配置記法の正式名称は以下の通りです：

**インライン方向（text-align 相当）**

| 記法       | 対応 CSS              | 備考        |
| ---------- | --------------------- | ----------- |
| `START:`   | `text-align: start`   | 旧 `LEFT:`  |
| `END:`     | `text-align: end`     | 旧 `RIGHT:` |
| `CENTER:`  | `text-align: center`  | 変更なし    |
| `JUSTIFY:` | `text-align: justify` | 変更なし    |

**ブロック方向（vertical-align 相当）**

CSS 仕様に `vertical-align` の論理的代替が存在しないため、`V-` プレフィックスを付けた独自記法を採用します。

| 記法        | 対応 CSS                   | 備考                                                                       |
| ----------- | -------------------------- | -------------------------------------------------------------------------- |
| `V-START:`  | `vertical-align: top`      | 旧 `TOP:`                                                                  |
| `V-END:`    | `vertical-align: bottom`   | 旧 `BOTTOM:`                                                               |
| `V-CENTER:` | `vertical-align: middle`   | 旧 `MIDDLE:`                                                               |
| `BASELINE:` | `vertical-align: baseline` | 変更なし（方向性を持たないため名称そのまま。`umd-v-baseline`クラスを新設） |

### 検討事項（リファレンスCSS）

- 意味を持つ色（`primary`/`danger`等）のオプション指定方法（CSS変数、テーマ設定オブジェクト、ビルド時設定など）の具体化
- リファレンスCSSの配布方法（npm パッケージ、CDN、生成物としてのみ提供 等）

### 実装計画（リファレンスCSS）残タスク

> クラス名改名・リファレンスCSS実装・色/サイズ系プラグインの整理・テーブルセル揃えの改称・`apply_block_placement`の論理名統一は完了済み。詳細は [apps/docs/src/ja/guide/architecture.md](apps/docs/src/ja/guide/architecture.md)・[apps/docs/src/ja/spec/plugin-system.md](apps/docs/src/ja/spec/plugin-system.md)・[apps/docs/src/ja/spec/inline-plugins.md](apps/docs/src/ja/spec/inline-plugins.md)・[apps/docs/src/ja/spec/table-features.md](apps/docs/src/ja/spec/table-features.md) を参照。

- [x] **UMDテーブルのセル装飾 `COLOR()`/`SIZE()` を`decoration_values.rs`へ移行**（`src/extensions/table/umd/decorations.rs`）: 独自実装の`is_bootstrap_color`/`get_bootstrap_size_class`を削除し、`&color()`/`&size()`と共有の`map_color_value_with_options`/`map_font_size_value`を使用するよう変更。出力クラスは`text-{color}`/`bg-{color}`/`fs-*`から`umd-color-*`/`umd-bg-*`/`umd-text-size-*`へ、パレットも16色に統一。適用先はこれまで通りセル自体（`<td>`/`<th>`、`cell.classes`/`cell.styles`）のまま変更なし。`allow_hex_colors`/`allow_custom_font_size`オプションも`ParserOptions`から`preprocess_conflicts`→`extract_umd_tables`→`parse_table`→`parse_cell_content`まで貫通させ、`&color()`/`&size()`と同じ挙動に統一（セル内容中の`項目&color(red){New!};`のようなネスト`&color()`との共存もテスト済み）
- [x] 既存テスト（`bootstrap_integration.rs` 等）の移行方針検討 — `bootstrap_integration.rs`を`tests/rendering_integration.rs`へリネーム（`examples/test_bootstrap_integration.rs`も`examples/test_reference_css.rs`へ）。ファイル名・個別テスト関数名・コメントに残っていた「Bootstrap」表記をUMD独自のumd-\*クラス前提の名称へ統一（2026年9月）
- [ ] ドキュメント更新
- [ ] インライン標準プラグイン（`dfn`/`kbd`/`samp`/`var`/`cite`/`q`/`small`/`bdi`/`ruby`/`time`/`data`/`bdo`/`sup`/`sub`）の個別正規表現の重複統合（優先度低）

---

## テスト結果

**総テスト数**: 308 tests (discoverable) ✅

> 注: テスト内訳は日次で変動するため、詳細な内訳は `cargo test -- --list` を基準とします。

**Phase 5 完了確認（2026-03-03）**:

- `cargo build --verbose` 成功
- `cargo test --verbose` 成功（ユニット・統合・doctest 全通過）

---

## 最近の実装（2026年8月）

### 2026年8月26日

#### リファレンスCSS整備・クラス名umd-\*統一

- 全SCSSファイルのBootstrapクラス名を `umd-*` プレフィックスへ改名（詳細は上表）
- `tokens.scss`: セマンティックトークン（`--umd-color-primary/success/danger/warning`）を削除、`light-dark()` に一本化、ハードコーディングされたhex値をOKLCHパレット変数参照へ置換
- `base.scss`: 全方向プロパティをCSS論理プロパティへ置換、`abbr[title]` スタイル追加（点線下線・緑・`cursor: help`）
- `components/outline.scss` 新規追加: 袋文字実装（`-webkit-text-stroke` + `paint-order: stroke fill`）
- `utilities/text.scss`: 縦方向アライメント（`umd-v-*`）・テキストサイズ（`umd-text-size-*`）クラス追加
- テキスト装飾記法の確定（`^^`/`~~`/`==`、`&outline()`、`&size()`）

### 2026年8月15日

#### Bidi対策のコードブロック向けオプション化

- `ParserOptions.allow_bidi_in_code_blocks`（デフォルト: `false`）を追加
- 無効時（デフォルト）: BiDi制御文字（`U+202A`-`U+202E` / `U+2066`-`U+2069`）はコードブロック内外を問わず除去
- 有効時: フェンス付きコードブロック（` ``` ` / `~~~`）内に限り BiDi制御文字を保持（RTLコードサンプルやTrojan Source型攻撃のデモ表示用途）。コードブロック外のBiDi制御文字、およびゼロ幅文字等の他の不可視文字はオプションの値に関わらず常に除去
- `src/sanitizer.rs` に `sanitize_opts` / `remove_disallowed_blank_chars_opts` を追加し、既存の `remove_ascii_control_chars_from_markup` と同じフェンス検出ロジックを共有
- `SECURITY.md` の記載を実際の挙動（コードブロック内も含めデフォルトで全除去）に合わせて修正

**テスト**: `sanitizer` 単体テスト7件追加、`tests/bidi_code_block_option.rs` 統合テスト3件追加

## 最近の実装（2026年4月〜5月）

- Rust バージョンを 1.95.0 にアップデート
- Punycode ドメインの視覚的脆弱性対策を実装
- Bidirectional (Bidi) テキストの脆弱性対策を追加
- 空文字の除去を実装（コードブロック以外の全要素に適用）
- npm パッケージ名を `universal-markdown` に変更

## 最近の実装（2026年2月〜3月）

### 2026年3月3日

#### 高度なUMD機能・ドキュメント同期

- 数式サポート（MathML出力）を実装済みとして反映
- ポップオーバー（インライン/ブロック）を実装済みとして反映
- インラインコード色サンプル（`#hex` / `rgb()` / `rgba()` / `hsl()` / `hsla()`）を実装
- 実装済み/予定ドキュメント間の整合を更新
- Phase 5（HTML生成・テスト整備）の完了条件を満たし、フェーズ状態を更新

**テスト**: `css_class_integration` 46/46 passing

### 2026年2月24日

#### ドキュメント体系の統一

- `.github/copilot-instructions.md` を簡潔なリファレンスに再設計
- `apps/docs/src/ja/guide/architecture.md` に開発者向けガイドを統合
- 重複情報を排除し、単一の情報源を確立

### 2026年2月20日-24日

#### メディア機能の最終化

- ブロック vs インライン自動判別実装
- インライン方向マージンクラス（`umd-block-*`）採用
- 幅制御を figure レベルに集約
- 右揃え・中央揃え・左揃え・両端揃えプレフィックス対応

**テスト**: 24/24 integration tests passing

### 2026年2月20日

#### コードブロック強化

- Mermaid SVG レンダリング
- 複数行コンテンツ対応
- CSS変数自動注入
- 言語別シンタックスハイライト対応

**テスト**: 12 code block tests passing

---

## 実装フェーズ

| Phase                   | 状態      | 期間           | 目標                           |
| ----------------------- | --------- | -------------- | ------------------------------ |
| 1: MVP (基本機能)       | ✅ 完了   | 1月-2月初      | Markdown + UMD基本             |
| 2: 準拠性向上           | ✅ 完了   | 2月初中        | CommonMark 75%+                |
| 3: 拡張機能             | ✅ 完了   | 2月中          | テーブル・プラグイン完成       |
| 4: 高度なUMD機能        | ✅ 完了   | 2月18日        | リスト内ブロック・タスク・属性 |
| 5: HTML生成・テスト整備 | ✅ 完了   | 2月24日-3月3日 | プロダクション品質             |
| 6: リリース準備         | 🚧 進行中 | 3月+           | 最適化・ドキュメント・配布     |

---

## 実装予定（次フェーズ）

### 短期（1-2週間）

1. **パフォーマンス最適化**
   - 正規表現パターンのキャッシング
   - 大規模ドキュメント処理の並列化検討
   - ベンチマーク測定

2. **ドキュメント完成**
   - Copilot Instructions の言語別バリアント（英語版）
   - API リファレンス自動生成
   - デモサイトの充実

### 中期（3-6週間）

**中期の予定なし**（2026年9月時点）。標準プラグイン内フットノート対応は設計調査の結果、
comrakへのパッチに近い実装コストに対して現時点では効果が見合わないと判断し、当面は
対応しない（長期的にcomrak依存を外す/forkする実装に移行する際に再評価）方針を確定
（「制限事項」の脚注参照参照）。シンタックスハイライト・Mermaidレンダリングの最適化は、
coreの責務ではなくなったためこのロードマップの対象外（ホスト側実装・`umd-mermaid`パッケージ側で検討する）。

### 長期（2ヶ月以降）

1. **テンプレートエンジン機能（将来構想）**
   - 仕様の段階的確定
   - バックエンド連携モデルの検証
   - 実装可否・優先度の再評価

---

## 技術的負債・改善項目

### 優先度：高

1. **ブロック装飾の複合処理最適化**
   - 現状: 各プレフィックスが個別に `<p>` タグ生成
   - 目標: 統一正規表現で1つのタグに統合
   - ファイル: `crates/umd-core/src/extensions/block_decoration.rs`, `crates/umd-core/src/extensions/alignment.rs`, `conflict_resolver.rs`

2. **テーブル装飾の統一**
   - セル装飾関数の標準化
   - クラスマッピング効率化

### 優先度：中

1. **WASM バイナリサイズ最適化**
   - LTO (Link Time Optimization) 有効化
   - 不使用機能の削除検討
   - 目標: dist/ < 200KB

2. **エラーメッセージの改善**
   - ユーザー向けエラーログ実装
   - デバッグモード（verbose）オプション

3. **syntect・mermaid-rs-renderer のオプショナル化** ✅ 完了（2026年9月）
   - syntect・mermaid-rs-rendererはcoreから削除（`[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`ごと除去）。
     `mermaid-rs-renderer`はfontdbのOSフォントディレクトリスキャン依存によりそもそもwasm32でビルドできなかったため、
     実際にwasmバイナリに含まれていたことは一度もない — 上の「バイナリサイズを圧迫」という当初の記述は不正確だった
     （実態はnative専用依存が同一クレートに同居していたことによる設計上の座りの悪さが本質的な問題）
   - `code_block.rs`は`language-*`クラスのパススルーとファイル名メタデータ処理のみに縮小。
     シンタックスハイライト・Mermaid/GeoJSON等のレンダリングはホストアプリケーション（Layer 2/3）の責務
   - CSS Custom Highlight API は2025年6月にBaseline 2025 (Newly available) に到達済み（Firefox含む主要ブラウザ最新版で利用可）
   - native版Mermaidレンダリング（mermaid-rs-renderer）が必要なホスト向けには、umd-core非依存の
     `umd-mermaid`ネイティブパッケージ（Node向けnapiアドオンかCLI、ビルド/SSR専用）として別途検討中。詳細未確定
   - 背景（当時の判断根拠）:
     - **Mermaid** は仕様が流動的で本家の破壊的変更に引きずられるリスクが高い。ホスト側の責務とする方がアーキテクチャ的に正しい
     - SEOへの影響はGoogleがJSを実行するため、コードブロックのSSRハイライトの「クローラー可視性」面での優位性は限定的。
       ただし Core Web Vitals（LCP/INP/CLS）というランキング要因および実ユーザー体験の速度には、SSRされた静的出力の方が有利

---

## 仕様確定事項

詳細は [apps/docs/src/ja/guide/planned-features.md](apps/docs/src/ja/guide/planned-features.md) を参照。実装済みの確定仕様（URL自動リンク・URLスキーム制限・文字サイズ記法・数式構文・フットノート・絵文字・改行タグ等）は各テーマ別ドキュメントに記載済みのためここでは省略。未実装のものは以下の通り：

- ✅（仕様確定・未実装） **テキスト装飾記法**: `__text__` は実装済み（`<u>`）。以下は仕様確定のみで未実装
  - `^^text^^` → `<span>` オーバーライン（`^`は「上」のニーモニック、ASCII範囲内）
  - `~~text~~` → `<span>` 波線アンダーライン（`~~`の形が波線に対応）
  - `==text==` → `<span>` アンダーライン + オーバーライン
  - `{- text -}` → `<del>` 削除（diff記法の`-`に対応）
- ✅（仕様確定・未実装） **袋文字プラグイン**: `&outline(fill, stroke){text}` — `-webkit-text-stroke` + `paint-order: stroke fill`

---

## 参考リソース

- **仕様**: [LukiWiki Rules](https://github.com/logue/LukiWiki-core/blob/master/docs/rules.md)
- **CommonMark**: [仕様書](https://spec.commonmark.org/)
- **GFM**: [GitHub Flavored Markdown](https://github.github.com/gfm/)

---

## ライセンス

Apache License 2.0

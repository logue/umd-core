# セキュリティ仕様

**最終更新**: 2027年1月1日

Universal Markdown の入力保護と出力安全化に関する実装仕様です。

## HTML入力制限

- HTMLタグに対応する構文はなく、`<` は常に文字として出力
- 標準プラグインの引数は、決められた語彙か、エスケープした属性値としてだけ出力

## 制御文字・不可視文字の除去

解析の前に除去します。文字参照で書いた場合も同じです。

- ASCII制御文字: `U+0000`-`U+001F`（TAB/LF/CR 除く）、`U+007F`
- BiDi制御文字: `U+061C`、`U+200E`、`U+200F`、`U+202A`-`U+202E`、`U+2066`-`U+2069`
- 幅のない文字など: `U+200B`-`U+200D`、`U+FEFF`、`U+3164`

既定ではコードブロックの中も対象です。`allow_bidi_in_code_blocks` を有効にすると、コードブロックの中の
ASCII制御文字とBiDi制御文字は残ります。その場合の安全性はホストの責任です。

## URL Sanitization

- `javascript:` と `vbscript:`: 常に拒否
- `data:`、`blob:`、`file:`: 既定で拒否。`allowed_schemes` で許可できる

拒否したリンクとメディアは、元の記述を文字として出力します。
大文字と小文字は区別しません。

## IDN警告マーカー

外部リンクのホストが IDN / punycode の場合、`umd-idn-warning-link` クラスを付けます。
表示はCSSで決めます。

## プラグインコンテンツの責任分界

プラグイン内容の最終サニタイズは、実行側（バックエンド実装）の責任です。

## 実装の主担当

- `crates/umd-core/src/sanitizer.rs`
- `crates/umd-core/src/url.rs`
- `crates/umd-core/src/html.rs`

## 主なテスト

- `crates/umd-core/src/sanitizer.rs` 内テスト
- `crates/umd-core/tests/adr.rs`

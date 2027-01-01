# はじめに

Universal Markdown (UMD) は、MarkdownをHTMLに変換するRust製のパーサーです。RustのクレートとWebAssemblyで使えます。

## 考え方

- **意味を持つHTML**: 文書の構造に合ったタグを出力し、検索とアクセシビリティに配慮します。
- **HTMLを書かない表現**: 色や配置、ルビなどを、HTMLを書かずに指定できます。
- **プラグインが土台**: Markdownの記法はプラグインの省略形です。`**text**` は `&strong(){text};` と同じです。
- **メディアの自動判別**: 画像の記法で、動画・音声・ダウンロードリンクも書けます。

背景は[Qiitaの記事](https://qiita.com/logue/items/244d6d31a63e3509418f)でも紹介しています。

## Rust

```bash
cargo add umd
```

```rust
let html = umd::parse("# Hello World\n\nThis is **bold** text.");
```

フロントマターと脚注を本文と分けて受け取るには、`parse_with_frontmatter` を使います。

```rust
let result = umd::parse_with_frontmatter("---\ntitle: My Document\n---\n\n# Content");

if let Some(frontmatter) = &result.frontmatter {
    println!("{}", frontmatter.content);
}
println!("{}", result.html);
```

## JavaScript

```bash
npm install universal-markdown
```

```javascript
import init, { parse } from 'universal-markdown';

await init();
const html = parse('# Hello World');
```

オプションは、2番目の引数にJSON文字列で渡します。

```javascript
const html = parse('[Guide](/docs)', JSON.stringify({ baseUrl: '/app' }));
```

オプションの一覧は[ランタイム機能](runtime-features.md)、Node.jsやTypeScriptの例とビルド手順は[WASMビルド](wasm-build.md)にあります。

## スタイルとアイコン

- 参照CSSは `universal-markdown/umd-reference.css` です。詳細は[リファレンスCSS](../spec/reference-css.md)にあります。
- アイコンは既定で `<iconify-icon>` を出力します。表示には、ホスト側でIconifyのスクリプトを読み込む必要があります。別のアイコンへの変更は[`icons` オプション](../spec/media-tags.mdx#icons)で行います。
- コードの色付けは行いません。`language-*` クラスを使ってホスト側で処理します。詳細は[コードブロック仕様](../spec/code-block-specification.md)にあります。

## 動作環境

- Rust 1.100.1以降
- WebAssembly、CSSカスタムプロパティ、CSS Layersに対応した最新のブラウザ

古いブラウザへの対応は、利用するアプリケーション側で行ってください。

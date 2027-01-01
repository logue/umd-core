# プラグインシステム

**最終更新**: 2027年1月1日

Universal Markdown のプラグイン構文と出力形式です。

UMDの土台はプラグインの呼び出しで、Markdownの記法はその省略形です。次の組は同じ結果になります。

| Markdown記法 | プラグイン |
| ------------ | ---------- |
| `**text**` | `&strong(){text};` |
| `*text*` / `_text_` | `&em(){text};` |
| `__text__` | `&u(){text};` |
| `''text''` | `&b(){text};` |
| `'''text'''` | `&i(){text};` |
| `~~text~~` | `&del(){text};` |
| `%%text%%` | `&s(){text};` |
| `\|\|text\|\|` | `&spoiler(){text};` |

## 構文

### インライン型

- `&function(arg1,arg2){content};`
- `&function{content};` / `&function(content);`（引数なし。`( )` の中はMarkdownとして解釈しない）
- `&function(arg1,arg2);`
- `&function;`

### ブロック型

- `@function(args){{ ... }}`
- `@function(args){...}`
- `@function(args)`
- `@function()`

### ブロック型（`::: 記法`）

Qiita/GROWI 系の記法との互換性のための代替構文です。`@function(args){{ ... }}`
と同じプラグインシステムに統合されており、出力形式・標準プラグイン（`@math` /
`@popover` / `@clear`）の扱いも共通です。

```umd
:::function args
content
:::
```

- **開始**: `:::function args` （`function` はプラグイン名、`args` は開始行の
  残り全体を引数文字列として使用。カンマ区切りで複数引数も指定可能）
- **終了**: `:::` のみからなる行
- プラグイン名は `:::` の直後に書きます。`:::function(args)` の形は使えません。
- **入れ子**: 非対応。内側の `:::name` は文字として扱い、最初の裸の `:::` で閉じます。標準プラグインの中では
  `@function(args){{ ... }}` を入れ子にできます。

## 引数

- カンマで区切り、前後の空白は取り除きます。
- `value`（位置引数）または `key=value` の形で書きます。キーは小文字の英数字をハイフンでつないだものです。
- カンマや `=`、括弧を含む値は `"..."` で囲みます。中では `\"` と `\\` が使えます。
- 同じキーは最後の値が有効です。
- 標準プラグインでは、位置引数は宣言順に名前へ対応します。`&color(red, gray){x};` と
  `&color(text=red, bg=gray){x};` は同じです。空の引数は省略とみなします（`&color(,gray){x};`）。

## 解釈の規則

| 場合 | 動作 |
| ---- | ---- |
| 標準プラグイン | 中身を解釈し、HTMLを直接出力する |
| 標準プラグインの引数が不正 | 中身だけを解釈して出力する |
| 標準外プラグイン | 中身を解釈せず、`<template>` に入れてホストに渡す |
| 閉じていないプラグイン | 開始行だけが文字になり、続きは通常どおり解釈する |
| 入れ子が上限（既定5）を超えた | 元の記述を `<span class="umd-error-deep-recursive">` に入れる |

`{{ }}` の対応で閉じる位置が決まります。字下げは影響しません。中にあるコードブロックが優先されます。
閉じ括弧のあとに文字があると、ブロック型のプラグインとして認識しません。

## 出力形式

プラグインは次の形式で出力されます。

- インライン: `<template class="umd-plugin umd-plugin-inline umd-plugin-{name}">...</template>`
- ブロック: `<template class="umd-plugin umd-block-plugin umd-plugin-{name}">...</template>`
- 引数は `<data value="番号またはキー">...</data>` で保持
- コンテンツはエスケープ済みテキストとして保持

バックエンド側（Nuxt/Laravel 等）で再パースして最終描画する設計です。

## 実際の出力例

### インラインプラグイン

入力:

```umd
&badge(primary){New};
&hint(info);
&clear;
```

出力例:

```html
<template class="umd-plugin umd-plugin-inline umd-plugin-badge">
  <data value="0">primary</data>
  New
</template>
<template class="umd-plugin umd-plugin-inline umd-plugin-hint">info</template>
<template class="umd-plugin umd-plugin-inline umd-plugin-clear"></template>
```

### ブロックプラグイン

入力:

```umd
@card(info){{
  **Markdown** content
}}

@toc(2)
```

出力例:

```html
<template class="umd-plugin umd-block-plugin umd-plugin-card">
  <data value="0">info</data>
  **Markdown** content
</template>
<template class="umd-plugin umd-block-plugin umd-plugin-toc"><data value="0">2</data></template>
```

### 標準プラグイン（直接HTML出力）

入力:

```umd
@detail(詳細, open){{
  内容
}}
@clear()
```

出力例:

```html
<details open>
  <summary>詳細</summary>
  <p>内容</p>
</details>
<div class="clearfix"></div>
```

### ブロックプラグイン（`::: 記法`）

入力:

```umd
:::alert warning
Something went wrong
:::
```

出力例:

```html
<template class="umd-plugin umd-block-plugin umd-plugin-alert">
  <data value="0">warning</data>
  Something went wrong
</template>
```

## TypeScript でのパース例

以下は UMD の HTML 出力から `template.umd-plugin` を抽出し、
関数名・引数・コンテンツを取り出す最小実装例です。

```ts
type UmdPluginNode = {
  name: string;
  args: Record<string, string>;
  content: string;
  rawClass: string;
};

export function parseUmdPlugins(html: string): UmdPluginNode[] {
  const doc = new DOMParser().parseFromString(html, "text/html");
  const templates = Array.from(
    doc.querySelectorAll<HTMLTemplateElement>("template.umd-plugin"),
  );

  return templates.map((tpl) => {
    const rawClass = tpl.getAttribute("class") ?? "";
    const classes = rawClass.split(/\s+/).filter(Boolean);
    const pluginClass = classes.find(
      (c) => c.startsWith("umd-plugin-") && c !== "umd-plugin-inline",
    );
    const name = pluginClass
      ? pluginClass.replace("umd-plugin-", "")
      : "unknown";

    // 位置引数のキーは "0"、"1"…、key=value のキーはその名前
    const args = Object.fromEntries(
      Array.from(tpl.content.querySelectorAll("data[value]")).map((n) => [
        n.getAttribute("value") ?? "",
        n.textContent ?? "",
      ]),
    );

    const fragment = tpl.content.cloneNode(true) as DocumentFragment;
    fragment.querySelectorAll("data[value]").forEach((n) => n.remove());
    const content = (fragment.textContent ?? "").trim();

    return { name, args, content, rawClass };
  });
}
```

補足:

- `content` は UMD 出力時にエスケープされているため、`textContent` 取得で元のテキスト表現を扱えます。
- 標準プラグインは `template` を使わず、HTMLを直接出力します。

## PHP でのパース例

以下は `DOMDocument + DOMXPath` で `template.umd-plugin` を抽出する例です。

```php
<?php

function parseUmdPlugins(string $html): array
{
    $doc = new DOMDocument('1.0', 'UTF-8');
    libxml_use_internal_errors(true);
    $doc->loadHTML('<?xml encoding="UTF-8">' . $html, LIBXML_HTML_NOIMPLIED | LIBXML_HTML_NODEFDTD);
    libxml_clear_errors();

    $xpath = new DOMXPath($doc);
    $nodes = $xpath->query("//template[contains(concat(' ', normalize-space(@class), ' '), ' umd-plugin ')]");

    $result = [];
    foreach ($nodes as $template) {
        $class = $template->attributes?->getNamedItem('class')?->nodeValue ?? '';
        $classes = preg_split('/\s+/', trim($class));

        $name = 'unknown';
        foreach ($classes as $c) {
            if (str_starts_with($c, 'umd-plugin-') && $c !== 'umd-plugin-inline') {
                $name = substr($c, strlen('umd-plugin-'));
                break;
            }
        }

        $args = [];
        foreach ($template->childNodes as $child) {
            if ($child->nodeName === 'data' && $child->attributes?->getNamedItem('value')) {
                $key = $child->attributes->getNamedItem('value')->nodeValue;
                $args[$key] = $child->textContent ?? '';
            }
        }

        $contentParts = [];
        foreach ($template->childNodes as $child) {
            if ($child->nodeName === 'data' && $child->attributes?->getNamedItem('value')) {
                continue;
            }
            $contentParts[] = $doc->saveHTML($child);
        }

        $content = html_entity_decode(trim(implode('', $contentParts)), ENT_QUOTES | ENT_HTML5, 'UTF-8');

        $result[] = [
            'name' => $name,
            'args' => $args,
            'content' => $content,
            'rawClass' => $class,
        ];
    }

    return $result;
}
```

補足:

- `args` のキーは、位置引数なら番号、`key=value` ならその名前です。
- 実運用では、`name` ごとにハンドラを分岐し、許可されたプラグインのみ実行してください。

## 関連ドキュメント

- ブロック型プラグインの概要は [block-plugins.md](block-plugins.md) を参照してください。
- インライン型プラグインの一覧は [inline-plugins.md](inline-plugins.md) を参照してください。

## 標準プラグイン

ブロック型:

- `@detail(summary[, open])`（`summary=`、`open=` でも指定可）
  - `<details><summary>...</summary>...</details>`
- `@clear()`
  - `<div class="clearfix"></div>`
- `@math(...)` / `@popover(...)`
  - [umd-extensions.md](umd-extensions.md) 参照

`@table(...)`は標準プラグインではありません（外部フレームワーク依存のテーブルバリエーション適用機能だったため削除。詳細は[table-features.md](table-features.md)）。`@table`/`:::table`は未知の関数名として汎用の`<template class="umd-plugin-table">`にフォールバックします。

インライン型（`&color()`, `&size()`, `&ruby()`, `&spoiler()` など）の標準プラグイン一覧は
[inline-plugins.md](inline-plugins.md) を参照してください。いずれも未知の関数名と異なり、
汎用の `<template class="umd-plugin-{name}">` を経由せず直接HTMLを出力します。

## 実装の主担当

- `crates/umd-core/src/standard.rs`（標準プラグインの一覧と出力）
- `crates/umd-core/src/syntax/args.rs`（引数の文法）
- `crates/umd-core/src/syntax/block.rs`、`crates/umd-core/src/syntax/inline.rs`（呼び出しの解析）

## 主なテスト

- `crates/umd-core/tests/adr.rs`
- `crates/umd-core/tests/conflict_resolution.rs`
- `crates/umd-core/examples/test_plugin_extended.rs`

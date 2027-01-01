# Reference CSS

UMDの参照CSSは、Rust/WASMコードとは分離した `packages/reference-css/src/` を編集元にします。RsbuildとSassで `packages/reference-css/dist/umd-reference.css` を生成します。

## Build

```bash
pnpm install
pnpm run build:css
```

WASMとCSSをまとめてビルドする場合は、リポジトリルートで `pnpm run build` を実行します。CSSは `packages/universal-markdown/dist/` にも取り込まれます。

## 色

参照CSSは `primary`・`success`・`danger` のような意味付きの色を持ちません。意味付きの色はホストアプリケーションが決めます。
参照CSSにあるのは、色相そのものを表す色（`umd-color-red`、`umd-bg-yellow` など）と、略語やIDN警告のように意味が固定された部品の色だけです。
色はすべて `light-dark()` で定義しているため、ライトとダークは自動で切り替わります。

## CSS 論理プロパティ

UMD が出力する HTML と参照CSSは、物理的な方向（`left` / `right`）を使わず、CSS 論理プロパティを使います。
`dir="rtl"` の文書では `start` / `end` が自動で反転し、縦書き（`writing-mode: vertical-rl`）でも崩れません。

| 物理プロパティ（使わない） | 論理プロパティ（使う）    |
| -------------------------- | ------------------------- |
| `text-align: left/right`   | `text-align: start/end`   |
| `margin-left/right`        | `margin-inline-start/end` |
| `padding-left/right`       | `padding-inline-start/end`|
| `border-left/right`        | `border-inline-start/end` |
| `left/right`（position）   | `inset-inline-start/end`  |
| `top/bottom`               | `inset-block-start/end`   |
| `width/height`             | `inline-size/block-size`  |
| `float: left/right`        | `float: inline-start/end` |

### 配置記法との対応

インライン方向（`text-align` 相当）:

| 記法       | CSS                   | 旧記法   |
| ---------- | --------------------- | -------- |
| `START:`   | `text-align: start`   | `LEFT:`  |
| `END:`     | `text-align: end`     | `RIGHT:` |
| `CENTER:`  | `text-align: center`  |          |
| `JUSTIFY:` | `text-align: justify` |          |

ブロック方向（`vertical-align` 相当）: CSS に `vertical-align` の論理版がないため、`V-` を付けた記法にしています。

| 記法        | CSS                        | 旧記法    |
| ----------- | -------------------------- | --------- |
| `V-START:`  | `vertical-align: top`      | `TOP:`    |
| `V-END:`    | `vertical-align: bottom`   | `BOTTOM:` |
| `V-CENTER:` | `vertical-align: middle`   | `MIDDLE:` |
| `BASELINE:` | `vertical-align: baseline` |           |

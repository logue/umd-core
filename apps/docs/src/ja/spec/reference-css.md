# Reference CSS

UMDの参照CSSは、Rust/WASMコードとは分離した `packages/reference-css/src/` を編集元にします。RsbuildとSassで `packages/reference-css/dist/umd-reference.css` を生成します。

## Build

```bash
pnpm install
pnpm run build:css
```

WASMとCSSをまとめてビルドする場合は、リポジトリルートで `pnpm run build` を実行します。CSSは `packages/universal-markdown/dist/` にも取り込まれます。

## Host colors

意味付きカラーは固定色ではなく、ホスト側の変数で上書きできます。

```css
.my-theme {
  --umd-host-primary: #6750a4;
  --umd-host-success: #217a4b;
  --umd-host-danger: #b42318;
  --umd-host-warning: #a15c00;
}
```

色相そのものを表す `text-red` や `bg-yellow` などは、既存のUMDクラス名を維持します。

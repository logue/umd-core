# AI Coding Assistant Guidelines & Project Stack

This repository is a monorepo combining a TypeScript frontend/base infrastructure with Rust-based WebAssembly (Wasm) modules. AI assistants must strictly adhere to the following stack definitions, architectural conventions, and agent-skill integrations.

## 1. Technology Stack

- **Frontend / Base**: TypeScript
- **Linter / Formatter (TS-ecosystem)**: Rslint (`rs lint`) and the rstack formatter (`rs fmt`)
- **Wasm / Backend**: Rust
- **Wasm Bindings**: wasm-bindgen, serde
- **Type Generation**: tsify-next (For auto-generating TS types from Rust structs/enums)
- **Wasm Build Tool**: wasm-pack (Managed via package.json scripts)

### Repository Layout

- `crates/umd-core`: the Rust crate (published to crates.io as `umd`), with its tests and examples.
- `packages/universal-markdown`: the npm package. Its build compiles the crate to Wasm and bundles the reference CSS.
- `packages/reference-css`: the reference stylesheet (Sass, private package).
- `apps/docs`: the documentation site. Edit the sources in `apps/docs/src`.
- `docs`: generated from `apps/docs` and ignored by Git. Never edit or commit it. GitHub Actions builds and deploys it to GitHub Pages on every push to `master`.
- The repository root holds only workspace manifests and repository-wide checks. Build configs live in each package.

---

## 2. Formatting & Linting Conventions

### [TypeScript / JavaScript / JSON]

- **Tool**: `rs lint` (Rslint) for linting and `rs fmt` for formatting, both through rstack. `anyl` (annealer) orders HTML and JSX attributes. `pnpm run lint` runs all of them.
- **Workflow**: Automated via **Format on Save** in the editor. `pnpm install` installs one Git hook through rstack (`rs hooks`): `.rstack/hooks/pre-commit` runs `rs staged`. Do not add other hook tools such as husky or lint-staged.
- **Strict Rule**: Never suggest adding Prettier configuration files or Prettier-related plugins.

### [Rust]

- **Tool**: `cargo fmt` (`rustfmt`) for formatting, `cargo clippy` for linting.
- **Workflow**: Automated via **Format on Save** in the editor.
- **Strict Rule**:
  - Rely purely on official Rust toolchains.
  - Follow default `rustfmt` rules (Indent: 4 spaces, Max line length: 100).

---

## 3. Rust <=> TypeScript Boundary (Wasm Safety)

To maintain absolute type safety across boundaries, never write manual `.d.ts` files for Wasm interfaces or use `any` in TypeScript. Always use **`tsify-next`** to sync data structures.

### Rust Implementation Rules

1. Derive `Tsify`, `Serialize`, and `Deserialize` for all shared `struct` and `enum` definitions.
2. Use `#[tsify(into_wasm_abi, from_wasm_abi)]` to allow the struct to be passed directly through Wasm functions.
3. Apply `#[serde(rename_all = "camelCase")]` to automatically bridge Rust's `snake_case` fields to TypeScript's `camelCase` conventions.

**Correct Example (Rust):**

```rust
use serde::{Deserialize, Serialize};
use tsify_next::Tsify;

#[derive(Tsify, Serialize, Deserialize)]
#[tsify(into_wasm_abi, from_wasm_abi)]
#[serde(rename_all = "camelCase")]
pub struct UserProfile {
    pub user_id: String,
    pub display_name: String,
    pub roles: Vec<String>,
}
```

### TypeScript Integration Rules

1. Consume the generated `*.d.ts` types output by the `wasm-pack` build process directly.
2. Treat generated interfaces as read-only; never modify them manually.

---

## 4. Architecture: Deferred Rendering Model

umd-core follows a **3-layer deferred rendering** design. The core principle is:

> **The core does not need to know what a plugin means.**

### Layer Responsibilities

| Layer                             | Owner     | Responsibility                                                                                                                                                                                                                                |
| --------------------------------- | --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Layer 1: umd-core (Rust/WASM)** | This repo | Parse UMD syntax, where Markdown notation is shorthand for standard plugins. Convert standard plugins to HTML and output other plugins as `<template>`/`<data>` placeholder tags. The core has no knowledge of non-standard plugin semantics. |
| **Layer 2: Host application**     | Consumer  | Interpret `<template>`/`<data>` placeholders and expand them into actual HTML/content. Implement domain-specific plugins here.                                                                                                                |
| **Layer 3: Frontend**             | Consumer  | Apply CSS classes (`umd-*`), handle client-side interaction and rendering.                                                                                                                                                                    |

### Decision Criterion: What Belongs in Core

**Include in core**: Markdown notation kept as shorthand for standard plugins, and inline/block syntax that UMD standardizes across all use cases. CommonMark compatibility is not a goal.

**Host/frontend responsibility**: Domain-specific processing, concrete interpretation of plugin semantics, visual presentation details.

When in doubt: if the meaning of a construct depends on _who is using UMD_, it belongs outside the core.

### `<template>`/`<data>` Placeholders

Plugin syntax that umd-core cannot resolve at parse time is emitted as a `<template>` or `<data>` tag. This ensures:

- Pages do not break if the host has not implemented the plugin — the tag is silently ignored by browsers.
- Host-specific rendering is achieved without modifying core.
- Frontend-only plugins are also possible.

```html
<!-- Input: &myplugin(arg){content} -->
<!-- umd-core output: -->
<template class="umd-plugin umd-plugin-inline umd-plugin-myplugin"
  ><data value="0">arg</data>content</template
>
```

### Contrast with PukiWiki

PukiWiki plugins generate HTML directly by inserting PHP code into the core. umd-core inverts this: plugins are pushed _outside_ the core, and communication happens through semantically neutral placeholder tags. The host decides how (and whether) to render them.

---

## 5. Commits, Releases and Publishing

### Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): description`.

- Types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.
- The scope is optional, e.g. `parser`, `css`, `docs`, `deps`.
- Mark breaking changes with `!` after the type or scope, or with a `BREAKING CHANGE:` footer.

### Project Documents

- `CHANGELOG.md`: what changed in each version, including release notes and completed work. Do not add separate release note files.
- `PLAN.md`: unfinished work only. Move completed items to `CHANGELOG.md`.
- `SECURITY.md`: vulnerability reporting and current security controls.
- `apps/docs/src/ja`: specifications, architecture and guides.
- Do not add other Markdown files to the repository root.

### Versioning

The crate and the npm package share one version and follow Semantic Versioning: patch for fixes, minor for backward-compatible features, major for breaking API or behavior changes.

### Release Checklist

1. Update the version in both `crates/umd-core/Cargo.toml` and `packages/universal-markdown/package.json` (the build fails if they differ).
2. Check the other metadata in `crates/umd-core/Cargo.toml`: `license`, `description`, `repository`, `homepage`, `documentation`, `keywords`, `categories`, `readme`.
3. Move the `Unreleased` entries in `CHANGELOG.md` to the new version, grouped by Added, Changed, Fixed and Removed.
4. Validate, and check that only expected files are packaged:

   ```bash
   cargo build --verbose
   cargo test --verbose
   cargo package -p umd --list
   ```

5. Publish the crate to crates.io (run `cargo login` once if needed). Publishing is irreversible, so agents must not run this without an explicit request.

   ```bash
   cargo publish -p umd
   ```

6. Create the Git tag `X.Y.Z` (no `v` prefix) and a GitHub Release with the summary from `CHANGELOG.md`.
7. Confirm that the crates.io page is updated, docs.rs builds, and the `README.md` examples match the public API.

Publishing the npm package is not covered by this checklist.

### When a Release Goes Wrong

- **Version already exists**: bump the version and retry.
- **Unexpected packaged files**: adjust `.gitignore` or the file layout and check `cargo package -p umd --list` again.
- **Incorrect release**: published crates cannot be deleted. Publish a corrected patch version, document the issue in `CHANGELOG.md`, and describe the upgrade path in the GitHub Release.

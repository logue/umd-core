# Copilot Instructions for umd-core

**最終更新**: 2027年1月1日

AI駆動開発のためのクイックリファレンス。詳細は [apps/docs/src/ja/guide/architecture.md](../apps/docs/src/ja/guide/architecture.md) を参照してください。

## 最初に読むべき内容

**パイプライン**（crates/umd-core/src/lib.rs:parse_with_frontmatter_opts）:

```
frontmatter抽出 → 禁止文字・コメント除去 → ブロック解析 → インライン解析 → HTML出力
```

Markdown記法は標準プラグインの糖衣構文です（`**x**` = `&strong(){x};`）。仕様の根拠は `apps/docs/src/ja/guide/adr.md` を参照。

## 何をどこで変更するか（クイックリファレンス）

| 対象機能                 | ファイル（`crates/umd-core/src/`） |
| ------------------------ | ---------------------------------- |
| 標準プラグイン、糖衣構文 | `standard.rs`                      |
| 色・サイズ・配置         | `decoration.rs`                    |
| ブロック構文、リスト     | `syntax/block.rs`                  |
| インライン構文           | `syntax/inline.rs`                 |
| テーブル                 | `syntax/table.rs`                  |
| メディア                 | `media.rs`                         |
| HTML出力、見出しID、脚注 | `render.rs`                        |

仕様のテストは `crates/umd-core/tests/adr.rs`（ADRのケース番号と対応）。

詳細は `apps/docs/src/ja/guide/architecture.md` の「何をどこで変更するか」セクション参照。

## プロジェクト規約（簡潔版）

- **構文木で扱う**: HTML生成後の文字列置換で直さない
- **線形時間**: 閉じ位置を毎回先読みせず、対応表を使う
- **UMD構文**:
  - 下線: `__text__` → `<u>`
  - プラグイン出力: `<template class="umd-plugin">` (バックエンド側で実行)
  - Base URL: `ParserOptions.base_url` で opt-in

詳細は `apps/docs/src/ja/guide/architecture.md` の「プロジェクト固有の規約」セクション参照。

## ワークフロー

### ドキュメント駆動

1. `PLAN.md` を読んでタスク理解
2. 新ルールは `apps/docs/src/ja/` に文書化（コード前に）
3. **完了定義**: コード + テストパス + 仕様更新

### ビルド・テスト

```bash
# ローカルCI実行
cargo build --verbose && cargo test --verbose

# 高速検証
cargo test --test adr
cargo test --test rendering_integration

# WASMビルド
pnpm run build      # リリースビルド
pnpm run build:dev  # 開発ビルド

# デモ実行
cargo run --example test_plugin_extended
```

詳細は `apps/docs/src/ja/guide/architecture.md` の「ビルド・テスト・デバッグワークフロー」セクション参照。

## crates.io公開ドキュメント運用

Rust crate の公開関連は以下を一次情報として扱う：

- `AGENTS.md` の「Commits, Releases and Publishing」 - コミット規約、リリース・crates.io 公開手順
- `CHANGELOG.md` - 変更履歴（Keep a Changelog 形式）
- `SECURITY.md` - 脆弱性報告（GitHub Security Advisory）

運用ルール：

- 公開前に `cargo build --verbose && cargo test --verbose` を必須実行
- 公開前に `cargo package -p umd --list` で同梱物を確認
- 公開時は Rust crate のみを対象とし、`packages/universal-markdown` の npm 公開手順は本スコープ外
- `README.md` は最小限の英語の案内だけにし、利用者向けの説明は `apps/docs/src/ja` に書く

## ドキュメント体系

- **[apps/docs/src/ja/guide/architecture.md](../apps/docs/src/ja/guide/architecture.md)** - システムアーキテクチャ、処理フロー、コンポーネント詳細、開発者ガイド
- **[apps/docs/src/ja/guide/implemented-features.mdx](../apps/docs/src/ja/guide/implemented-features.mdx)** - 実装済み機能のリファレンス
- **[apps/docs/src/ja/guide/planned-features.mdx](../apps/docs/src/ja/guide/planned-features.mdx)** - 実装予定機能の仕様
- **[apps/docs/src/ja/guide/adr.md](../apps/docs/src/ja/guide/adr.md)** - システムや設計における重要な意思決定とその背景（「なぜその技術を選んだのか」）
- **[PLAN.md](../PLAN.md)** - 未実装機能と実装計画
- **[README.md](../README.md)** - プロジェクト概要とユーザー向けドキュメント
- **[AGENTS.md](../AGENTS.md)** - 開発規約、コミット規約、リリース・公開手順
- **[CHANGELOG.md](../CHANGELOG.md)** - 変更履歴
- **[SECURITY.md](../SECURITY.md)** - セキュリティポリシー

## 複数AI対応

このプロジェクトは複数のAIエージェント（Gemini, Grok等）での開発を想定しています。以下を徹底してください：

- 明確で冗長性のあるドキュメント
- 仕様書とコードの一貫性維持
- 実装完了は「テストパス」と「仕様更新」の両方で定義

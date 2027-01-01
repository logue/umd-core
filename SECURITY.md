# Security Policy

## Reporting a Vulnerability

Please report security issues through GitHub Security Advisory:

- <https://github.com/logue/umd-core/security/advisories/new>

Do not open public issues for unpatched vulnerabilities.

## What to include

Please include:

- Affected version(s)
- Reproduction steps or proof of concept
- Impact assessment
- Suggested mitigation (if available)

## Response process

Maintainers will:

1. Acknowledge receipt.
2. Assess severity and impact.
3. Prepare and release a fix.
4. Publish coordinated disclosure details after remediation.

## Scope

This policy covers the Rust crate in this repository. External integrations and downstream deployments are handled by their respective maintainers.

## Security controls (current behavior)

- There is no syntax for HTML tags. `<` in the source is always output as text.
- `javascript:` and `vbscript:` links are always refused. `data:`, `blob:` and `file:` are refused unless enabled with `ParserOptions.allowed_schemes`. A refused link is output as its source text.
- Suspicious invisible characters (including control and BiDi control characters) are removed from text and URL inputs, including inside fenced code blocks:
  - `U+200B`, `U+200C`, `U+200D`, `U+FEFF`, `U+3164`
  - `U+061C`, `U+200E`, `U+200F` (ALM, LRM, RLM)
  - `U+202A`-`U+202E` (LRE, RLE, PDF, LRO, RLO)
  - `U+2066`-`U+2069` (LRI, RLI, FSI, PDI)
- `ParserOptions.allow_bidi_in_code_blocks` (default: `false`) preserves BiDi and ASCII control characters inside fenced code blocks, e.g. to show RTL code samples or terminal escape sequences. The host is then responsible for sanitizing them. All other invisible characters remain stripped.
- For directional text use-cases, use UMD inline syntax instead of raw BiDi control characters:
  - `&bdi(ltr){content};` (or `rtl`) for bidirectional isolation with explicit direction
- Allowed blank characters are only:
  - `U+0020` (half-width space)
  - `U+3000` (full-width space)
- Homograph-risk mitigation for external links:
  - For `http/https` links with non-ASCII hostnames or `xn--` punycode labels, UMD adds `class="umd-idn-warning-link"`. The reference CSS shows a warning sign.
  - This is a visual warning and does not block the link.
- ASCII control characters are stripped from document text before parsing:
  - Removed: `U+0000`–`U+0008`, `U+000B`, `U+000C`, `U+000E`–`U+001F`, `U+007F` (DEL)
  - Preserved: `U+0009` (TAB), `U+000A` (LF), `U+000D` (CR) — required for Markdown formatting
  - This includes fenced code blocks, unless `allow_bidi_in_code_blocks` is enabled
- The content of non-standard plugins is output as escaped text in a `<template>`. A host that turns it into HTML is responsible for sanitizing the result.

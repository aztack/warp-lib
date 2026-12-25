# `ipynb_parser`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Read-only Jupyter (.ipynb) notebook parser converting markdown cells, code cells, and saved outputs into FormattedText.**

| Property | Value |
| --- | --- |
| Package | `ipynb_parser` (`v0.1.0`, Rust 2024) |
| Path | `shared/ipynb_parser` |
| License | `AGPL-3.0-only` |
| Targets | `ipynb_parser` (lib) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`ipynb_parser` parses standard Jupyter Notebook JSON (`.ipynb`) files into `markdown_parser::FormattedText` so `warp_editor` can display notebooks with syntax-fenced code cells, rendered Markdown cells, and preserved stream/error/display outputs (without executing kernels).

## Key Exports

- **`ipynb_to_formatted_text(raw_json: &str) -> Result<FormattedText, IpynbError>`**: Parses notebook cells and saved outputs into structured rich text.
- **`raw_fallback_formatted_text(raw: &str) -> FormattedText`**: Graceful plain-text fallback when a file is malformed JSON.
- **`IpynbError`**: Structured parse/schema errors via `thiserror`.

## Build & Test

```bash
cargo test -p ipynb_parser
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`markdown_parser`](../markdown_parser/README.md) (`shared/markdown_parser`, AGPL-3.0-only)

### Used By

- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)

### Notable External Crates

`serde`, `serde_json`, `thiserror`

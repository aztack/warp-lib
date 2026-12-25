# `markdown_parser`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Zero-internal-dependency Markdown & HTML parser producing Warp's structured FormattedText rich-text IR and incremental line deltas.**

| Property | Value |
| --- | --- |
| Package | `markdown_parser` (`v0.1.0`, Rust 2024) |
| Path | `shared/markdown_parser` |
| License | `AGPL-3.0-only` |
| Targets | `markdown_parser` (lib) |
| Cargo Features | None |
| Source Files | 4 Rust files |

## Overview

`markdown_parser` parses CommonMark/GFM Markdown (including YAML frontmatter, headings, nested ordered/unordered/task lists, fenced code blocks, GFM tables, inline code, links, images) and HTML fragments (via `html5ever`) into Warp's UI-agnostic `FormattedText` representation.

It feeds directly into `warpui_core` rich-text elements, `warp_editor::Buffer::from_formatted_text`, and `ipynb_parser`.

## Key Modules & Exports

| Module / Export | Purpose |
| --- | --- |
| `markdown_parser::parse_markdown` | Parses full Markdown documents into `Result<FormattedText>` |
| `parse_markdown_with_gfm_tables` | Enables GFM pipe-table parsing (`FormattedTable`) |
| `parse_inline_markdown` | Parses inline styles (bold, italic, strikethrough, inline code, hyperlinks) |
| `html_parser::parse_html` | Converts pasted or embedded HTML into `FormattedText` |
| `compute_formatted_text_delta` | Computes `FormattedTextDelta` (common prefix + replaced suffix) for smooth streaming Markdown rendering (e.g., LLM output) |
| `weight.rs` | Font-weight helpers |

## Usage Example

```rust
use markdown_parser::parse_markdown;

let doc = parse_markdown("# Title

- **Bold** item with [link](https://warp.dev)")?;
assert!(!doc.lines.is_empty());
```

## Build & Test

```bash
cargo test -p markdown_parser
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

- [`ipynb_parser`](../ipynb_parser/README.md) (`shared/ipynb_parser`)
- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)
- [`warp_editor_examples`](../../WarpEditor/examples/README.md) (`WarpEditor/examples`)
- [`warpui`](../../WarpUI/warpui/README.md) (`WarpUI/warpui`)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`)

### Notable External Crates

`anyhow`, `enum-iterator`, `html5ever`, `itertools`, `markup5ever_rcdom`, `nom`, `serde_yaml`

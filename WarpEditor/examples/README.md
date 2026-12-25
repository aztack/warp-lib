# `warp_editor_examples`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Headless WarpEditor + Vim engine lab (editor_engine_lab) exercising Markdown AST round-trips, multi-cursor regex edits, Histogram diff, undo/redo, Vim FSA events, and a 50k-line Rope benchmark.**

| Property | Value |
| --- | --- |
| Package | `warp_editor_examples` (`v0.1.0`, Rust 2024) |
| Path | `WarpEditor/examples` |
| License | `AGPL-3.0-only` |
| Targets | `editor_engine_lab` (bin) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`warp_editor_examples` builds the `editor_engine_lab` CLI binary, hosting `warp_editor` and `vim` inside `warpui::platform::AppBuilder::new_windowless` with a concrete `DocumentEditor` implementing `CoreEditorModel`.

## Subcommands & Demo Stages

- **`demo`** (default) runs 4 verified stages end-to-end:
  1. **Rich Markdown Model & Outline**: Parses a technical spec via `markdown_parser::parse_markdown` -> `Buffer::from_formatted_text`, prints `outline_blocks()`, scans `link_url_at_offset`, and exports round-trip Markdown & HTML.
  2. **Regex Search, Multi-Cursor Batch Replace, Histogram Diff & Undo/Redo**: Runs lazy-DFA regex search over the `SumTree`, batch-replaces matches via `InsertAtCharOffsetRanges`, adds 3 live cursors, applies an `imara-diff` Histogram `text_diff` reload, and asserts exact byte-for-byte equality across `undo(2)` -> `redo(2)`.
  3. **Vim FSA & Structural Helpers**: Feeds `Esc`, `3j`, `2w`, `ci"`, `di(`, `dd`, `vaw`, `u`, `Ctrl-r` into `VimModel`, collects the emitted `VimEvent` stream via WarpUI's entity subscription bus, and demonstrates bracket matching, `w` vs `W` word iteration, and paragraph boundaries on Rust code.
  4. **50,000-Line SumTree Rope Benchmark**: Builds a 3.00 MB (50,000-line) document, measures rope construction, O(log n) mid-file insertion, and full-document non-contiguous lazy-DFA regex scanning.
- **`outline <file.md>`**: Parses any local Markdown file into a `Buffer` and prints its block outline, links, and export metrics.
- **`search <pattern> <file> [--regex] [-i]`**: Loads any local file into a `SumTree` buffer and runs lazy-DFA search with timing output.

## Running

```bash
cargo run -p warp_editor_examples -- demo
cargo run -p warp_editor_examples -- outline README.md
cargo run -p warp_editor_examples -- search "Warp[A-Z][a-z]+" README.md --regex
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`markdown_parser`](../../shared/markdown_parser/README.md) (`shared/markdown_parser`, AGPL-3.0-only)
- [`string-offset`](../../shared/string-offset/README.md) (`shared/string-offset`, AGPL-3.0-only)
- [`vim`](../vim/README.md) (`WarpEditor/vim`, AGPL-3.0-only)
- [`warp_editor`](../editor/README.md) (`WarpEditor/editor`, AGPL-3.0-only)
- [`warp_features`](../../shared/warp_features/README.md) (`shared/warp_features`, AGPL-3.0-only)
- [`warpui`](../../WarpUI/warpui/README.md) (`WarpUI/warpui`, MIT)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

Leaf package (top-level application/example binary).

### Notable External Crates

`anyhow`, `clap`, `env_logger`, `futures-lite`, `pathfinder_color`, `vec1`

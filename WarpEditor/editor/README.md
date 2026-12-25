# `warp_editor`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Rich-text and code editor engine backed by a SumTree B-tree rope, 1-indexed anchor multi-cursor model, non-contiguous lazy-DFA regex search, Histogram incremental diff, and virtualized viewport layout.**

| Property | Value |
| --- | --- |
| Package | `warp_editor` (`v0.1.0`, Rust 2024) |
| Path | `WarpEditor/editor` |
| License | `AGPL-3.0-only` |
| Targets | `warp_editor` (lib), `buffer_bench` (bench), `char_cell_bench` (bench), `text_layout_bench` (bench) |
| Cargo Features | `test-util` |
| Source Files | 59 Rust files |

## Overview

`warp_editor` (`WarpEditor/editor`) is Warp's full-featured rich-text, Markdown, Jupyter notebook, and code editing engine. Unlike simple `String`-backed text boxes, it stores styled text runs, block markers (headings, lists, code blocks, tables, Mermaid diagrams, embedded items), and hyperlink metadata inside a persistent **B-tree Rope (`sum_tree::SumTree`)** with O(log n) seeks and cheap structural clones.

## Core Architecture & Runtime Mechanics

1. **SumTree Rope & 1-Indexed Coordinate Space (`content/buffer.rs`, `content/anchor.rs`)**:
   - Editable characters start at `CharOffset(1)` (offset `0` is the leading block-style marker).
   - Cursors, selections, decorations, and search results are tracked with `Anchor`s that remain stable across concurrent or multi-range edits.
2. **Unified `CoreEditorModel` Trait (`model.rs`)**:
   - Coordinates `Buffer`, `BufferSelectionModel`, `SelectionModel`, and `RenderState`.
   - Enforces synchronous `on_buffer_version_updated` notifications whenever edits (`BufferEditAction`) mutate content, supporting simultaneous multi-cursor edits (`InsertAtCharOffsetRanges`) and full transactional `undo`/`redo`.
3. **Non-Contiguous Lazy-DFA Search (`content/find.rs`, `search.rs`)**:
   - Scans the `SumTree` chunk-by-chunk with `regex_automata::hybrid::dfa::DFA` without flattening multi-megabyte documents into a contiguous `String`, yielding periodically so async searches stay cancellable.
4. **Incremental File Reload via Histogram Diff (`content/diff.rs`)**:
   - `text_diff(old, new)` uses `imara_diff` (Histogram algorithm) and converts byte hunks into 1-indexed `CharOffset` buffer edits (`to_char_offset_edits`), updating open buffers without wiping undo history or losing cursors.
5. **Rich Document Outlining & Export (`content/outline.rs`, `content/markdown.rs`)**:
   - Fast `outline_blocks()` iterator walks block-count summaries directly in the `SumTree` for table-of-contents indexing.
   - Supports bidirectional Markdown (`Buffer::from_formatted_text` / `to_markdown`), HTML export (`ranges_as_html`), and read-only Jupyter `.ipynb` ingestion via `ipynb_parser`.
6. **Virtualized GPU Viewport & Vim Integration (`render/`, `editor.rs`)**:
   - `RenderState` lazily lays out only visible blocks inside the viewport and integrates `vim::vim::VimModel` for modal editing.

> **Standalone Host Note**: Initialize `warp_features::mark_initialized()` (and enable `warp_features::RELEASE_FLAGS` as desired) once at startup before invoking Markdown/editor paths in debug builds.

## Key Modules

| Module | Responsibility |
| --- | --- |
| `content/` | `Buffer`, `Anchor`, `SearchConfig`/`Query`, `TextDiff`, `BlockOutline`, `BufferSelectionModel`, `UndoStack`, Markdown/HTML serialization |
| `model.rs` | `CoreEditorModel` trait and `BufferUpdateWrapper` |
| `selection.rs` | Visual/word/line/block selection motions and multi-cursor management |
| `search.rs` | Stateful `Searcher` model subscribing to live `BufferEvent`s |
| `render/` | `RenderState`, `RichTextStyles`, `Viewport`, `OffsetMap`, GPU block elements (headers, lists, tables, code, mermaid, images) |
| `decoration.rs` | Syntax highlights, search match fills, underlines, and custom decorations |
| `editor.rs` & `multiline.rs` | High-level editor view wiring and line-ending normalized strings |

## Build & Test

```bash
cargo build -p warp_editor
cargo test -p warp_editor
cargo bench -p warp_editor --no-run
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`asset_cache`](../../shared/asset_cache/README.md) (`shared/asset_cache`, AGPL-3.0-only)
- [`ipynb_parser`](../../shared/ipynb_parser/README.md) (`shared/ipynb_parser`, AGPL-3.0-only)
- [`markdown_parser`](../../shared/markdown_parser/README.md) (`shared/markdown_parser`, AGPL-3.0-only)
- [`string-offset`](../../shared/string-offset/README.md) (`shared/string-offset`, AGPL-3.0-only)
- [`sum_tree`](../../shared/sum_tree/README.md) (`shared/sum_tree`, AGPL-3.0-only)
- [`vim`](../vim/README.md) (`WarpEditor/vim`, AGPL-3.0-only)
- [`warp_core`](../../shared/warp_core/README.md) (`shared/warp_core`, AGPL-3.0-only)
- [`warp_errors`](../../shared/warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)
- [`warp_features`](../../shared/warp_features/README.md) (`shared/warp_features`, AGPL-3.0-only)
- [`warp_util`](../../shared/warp_util/README.md) (`shared/warp_util`, AGPL-3.0-only)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

- [`warp_editor_examples`](../examples/README.md) (`WarpEditor/examples`)

### Notable External Crates

`anyhow`, `arrayvec`, `async-channel`, `bytes`, `enum-iterator`, `float-cmp`, `futures-lite`, `html5ever`, `imara-diff`, `instant`, `itertools`, `lazy_static` (+22 more)

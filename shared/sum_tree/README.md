# `sum_tree`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Persistent copy-on-write B-tree (SumTree) with multi-dimensional Monoid summaries and O(log n) Cursor/FilterCursor seeking.**

| Property | Value |
| --- | --- |
| Package | `sum_tree` (`v0.1.0`, Rust 2024) |
| Path | `shared/sum_tree` |
| License | `AGPL-3.0-only` |
| Targets | `sum_tree` (lib) |
| Cargo Features | `test-util` |
| Source Files | 2 Rust files |

## Overview

`sum_tree` implements an immutable, reference-counted (**`Arc<Node<T>>`**) B-tree parameterized over arbitrary Monoid summaries (`Item::Summary`). Cloning a tree is O(1); editing copies only the O(log n) path to the root while sharing unmodified subtrees.

It is the core data structure backing `warp_editor::content::buffer::Buffer` (B-tree Rope with simultaneous byte, char, line, UTF-16, link, and block-count dimensions) as well as `warpui_core` / `warpui` layout/text structures.

## Core Traits & Types

- **`Item`**: Associates an item type with an additive `Summary` monoid.
- **`KeyedItem`**: Extends `Item` with an ordered `Key` dimension for sorted maps/sets.
- **`Dimension<'a, Summary>`**: Projects a `Summary` along one searchable axis (e.g., `CharOffset`, `ByteOffset`, `BlockCount`).
- **`SumTree<T>`**: Supports `push`, `append`, `edit` (batch sorted `Edit::Insert`/`Edit::Remove`), `slice`, and O(1) `summary()`.
- **`Cursor` & `FilterCursor`**: Seek across any `Dimension` with `SeekBias::Left` or `SeekBias::Right` in O(log n) time.

## Build & Test

```bash
cargo test -p sum_tree
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`warp_errors`](../warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)

### Used By

- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)
- [`warpui`](../../WarpUI/warpui/README.md) (`WarpUI/warpui`)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`)

### Notable External Crates

`arrayvec`, `log`

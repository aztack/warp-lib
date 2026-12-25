# `string-offset`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Zero-dependency strongly-typed text coordinate primitives: CharOffset, ByteOffset, StringRange, and CharCounter.**

| Property | Value |
| --- | --- |
| Package | `string-offset` (`v0.0.0`, Rust 2024) |
| Path | `shared/string-offset` |
| License | `AGPL-3.0-only` |
| Targets | `string_offset` (lib) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`string-offset` prevents off-by-one and byte-vs-char indexing bugs across `warpui_core`, `warp_editor`, `vim`, `warp_terminal`, `warp_completer`, and `secret_redaction` by enforcing distinct newtypes for UTF-8 byte positions and Unicode scalar (char) positions.

## Core Types

- **`CharOffset`** & **`ByteOffset`**: Newtype wrappers around `usize` supporting `zero()`, `as_usize()`, `empty_range()`, `add_signed(isize)`, `range(Range<usize>)`, arithmetic operators, `GetSize`, and `serde`.
- **`StringRange`**: Pairs `char_range: Range<usize>` with `byte_range: Range<usize>` so consumers (e.g., `secret_redaction`) can slice UTF-8 strings directly while reporting UI character columns.
- **`CharCounter`**: Incrementally converts byte offsets to char offsets during single-pass scanning.

## Usage Example

```rust
use string_offset::{ByteOffset, CharOffset};

let start = CharOffset::from(1);
let end = start.add_signed(12);
let span = start..end;
assert_eq!(span.end.as_usize(), 13);
let _b = ByteOffset::zero();
```

## Build & Test

```bash
cargo test -p string-offset
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

- [`secret_redaction`](../../WarpTerminal/secret_redaction/README.md) (`WarpTerminal/secret_redaction`)
- [`vim`](../../WarpEditor/vim/README.md) (`WarpEditor/vim`)
- [`warp_completer`](../../WarpTerminal/warp_completer/README.md) (`WarpTerminal/warp_completer`)
- [`warp_core`](../warp_core/README.md) (`shared/warp_core`)
- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)
- [`warp_editor_examples`](../../WarpEditor/examples/README.md) (`WarpEditor/examples`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`)

### Notable External Crates

`get-size`, `num-traits`, `serde`

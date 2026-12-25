# `vim`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**UI-agnostic Vim modal editing finite-state automaton (VimFSA / VimModel), registers, text objects, and structural TextBuffer navigation helpers.**

| Property | Value |
| --- | --- |
| Package | `vim` (`v0.1.0`, Rust 2024) |
| Path | `WarpEditor/vim` |
| License | `AGPL-3.0-only` |
| Targets | `vim` (lib) |
| Cargo Features | None |
| Source Files | 13 Rust files |

## Overview

`vim` (`WarpEditor/vim`) implements Vim modal keybinding parsing and structural text motions completely decoupled from any specific editor rendering layer. Its core `VimFSA` state machine consumes individual characters and `Keystroke`s, tracks counts/operators/registers/dot-repeat state, and emits structured `VimEvent` values.

## Core Capabilities

- **Finite-State Automaton (`vim::VimFSA` & `vim::VimModel`)**:
  - Supports **Normal**, **Insert** (default to match shell vi-mode), **Visual** (charwise/linewise), and **Replace** modes.
  - Parses compound count + operator + motion/text-object sequences such as `3j`, `2w`, `ci"`, `di(`, `dd`, `vaw`, `f<ch>`/`;`/`,`, named registers (`"a`), `u`/`Ctrl-r`, and `.` dot-repeat.
  - `VimModel` wraps `VimFSA` as a `warpui_core::Entity<Event = VimEvent>` so any view or headless recorder can subscribe reactively.
- **Generic `TextBuffer` Navigation Helpers**:
  - `vim_find_matching_bracket`: balanced nested `()`, `[]`, `{}` lookup in either direction.
  - `vim_word_iterator_from_offset`: accurate Vim `w`/`W`/`b`/`B`/`e`/`E`/`ge`/`gE` word vs BIGWORD iteration.
  - `find_next_paragraph_end` & `find_previous_paragraph_start`: `}`/`{` paragraph boundaries.
  - `vim_find_char_on_line`: single-line `f`/`F`/`t`/`T` character lookup.
  - `text_objects/`: inner/around word, quote, bracket block, line, and paragraph range calculators.
- **Registers (`register.rs`)**: Named, unnamed (`"`), and black-hole (`_`) register management.

## Usage Example

```rust
use vim::vim::{BracketChar, Direction, WordBound, WordType};
use vim::{vim_find_matching_bracket, vim_word_iterator_from_offset};
use string_offset::CharOffset;

let match_off = vim_find_matching_bracket(
    buffer,
    &BracketChar::try_from('{').unwrap(),
    CharOffset::from(43),
);
let next_words: Vec<CharOffset> = vim_word_iterator_from_offset(
    CharOffset::from(1),
    buffer,
    Direction::Forward,
    WordBound::Start,
    WordType::BigWord,
)?.take(5).collect();
```

## Build & Test

```bash
cargo build -p vim
cargo test -p vim
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`string-offset`](../../shared/string-offset/README.md) (`shared/string-offset`, AGPL-3.0-only)
- [`warp_core`](../../shared/warp_core/README.md) (`shared/warp_core`, AGPL-3.0-only)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

- [`warp_editor`](../editor/README.md) (`WarpEditor/editor`)
- [`warp_editor_examples`](../examples/README.md) (`WarpEditor/examples`)

### Notable External Crates

`anyhow`, `itertools`, `log`, `unindent`

# `regex_dfas`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Forward and reverse lazy-DFA regex matcher with thread-safe pooled caches for streaming byte-by-byte scans over non-contiguous buffers.**

| Property | Value |
| --- | --- |
| Package | `regex_dfas` (`v0.0.0`, Rust 2024) |
| Path | `shared/regex_dfas` |
| License | `AGPL-3.0-only` |
| Targets | `regex_dfas` (lib) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`regex_dfas` wraps `regex_automata::hybrid::dfa::DFA` into paired forward and reverse lazy DFAs with thread-safe `Pool<Cache>` state caches. It enables zero-copy regex search over non-contiguous data structures such as `warp_terminal::BlockGrid` cells and `secret_redaction` streaming scanners.

## Key Exports

- **`FindConfig`**: Configures `is_regex_enabled` (literal escaping vs regex) and `is_case_sensitive`.
- **`RegexDFAs`**:
  - `RegexDFAs::new(pattern)` / `new_with_config(pattern, FindConfig)`
  - `RegexDFAs::new_many(&[&str], enable_unicode_word_boundary, ...)` — compiles dozens of secret patterns into a single multi-pattern DFA.
  - Exposes pooled forward and reverse DFA caches for bidirectional terminal search.

## Usage Example

```rust
use regex_dfas::{FindConfig, RegexDFAs};

let dfas = RegexDFAs::new_with_config(
    r"ERR-\d{4}",
    FindConfig { is_regex_enabled: true, is_case_sensitive: true },
).expect("valid pattern");
```

## Build & Test

```bash
cargo test -p regex_dfas
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

- [`secret_redaction`](../../WarpTerminal/secret_redaction/README.md) (`WarpTerminal/secret_redaction`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warp_terminal_examples`](../../WarpTerminal/examples/README.md) (`WarpTerminal/examples`)

### Notable External Crates

`regex`, `regex-automata`

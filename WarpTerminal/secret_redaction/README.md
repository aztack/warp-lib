# `secret_redaction`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**High-performance multi-pattern secret detection and redaction with Enterprise vs User rule precedence and dual string/terminal-grid DFA engines.**

| Property | Value |
| --- | --- |
| Package | `secret_redaction` (`v0.0.0`, Rust 2024) |
| Path | `WarpTerminal/secret_redaction` |
| License | `AGPL-3.0-only` |
| Targets | `secret_redaction` (lib) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`secret_redaction` detects and masks sensitive credentials (API keys, cloud tokens, JWT/Bearer headers, private keys, and custom enterprise secrets) in both plain strings and `warp_terminal::BlockGrid` cell grids.

## Core Mechanics

- **Dual Compiled Matchers (`SecretsRegex`)**:
  - Compiles all active rules once into both a `regex_automata::meta::Regex` (for fast string scanning) and a `regex_dfas::RegexDFAs` (for byte-by-byte streaming scans across non-contiguous terminal grid cells).
  - Stored in a global `Mutex<Arc<SecretsRegex>>` (`SECRETS_REGEX`) so readers clone an `Arc` in O(1) without blocking writers.
- **Enterprise vs User Priority (`SecretLevel`)**:
  - `set_user_and_enterprise_secret_regexes(user, enterprise)` orders enterprise patterns ahead of user patterns and deduplicates overlapping rules.
  - `merge_sorted_ranges_with_levels` merges overlapping matches while preserving the higher-priority `SecretLevel::Enterprise` classification.
- **Default Pattern Catalog (`regexes` module)**: Ships curated regex patterns for common cloud providers and credential formats.

## Key Public API

| Function / Type | Purpose |
| --- | --- |
| `set_user_and_enterprise_secret_regexes` | Atomically compiles and publishes user + enterprise secret regex sets |
| `find_secrets_in_text` | Returns sorted, merged `Vec<StringRange>` spans for detected secrets |
| `find_secrets_in_text_with_levels` | Returns `Vec<(StringRange, SecretLevel)>` distinguishing Enterprise vs User matches |
| `redact_secrets(&mut String)` | Masks every matched secret character in-place with `*` (`SECRET_REDACTION_REPLACEMENT_CHARACTER`) |
| `SECRETS_REGEX` | Shared `Arc<SecretsRegex>` consumed directly by `warp_terminal`'s grid scanner |

## Usage Example

```rust
use regex::Regex;
use secret_redaction::{
    find_secrets_in_text_with_levels, redact_secrets, set_user_and_enterprise_secret_regexes,
};

let user = [Regex::new(r"AKIA[0-9A-Z]{16}").unwrap()];
let enterprise = [Regex::new(r"ENT_TOKEN_[A-Z0-9]{12}").unwrap()];
set_user_and_enterprise_secret_regexes(&user, &enterprise);

let mut line = "key=AKIAIOSFODNN7EXAMPLE corp=ENT_TOKEN_A1B2C3D4E5F6".to_string();
let hits = find_secrets_in_text_with_levels(&line);
println!("Matched {} secrets: {hits:?}", hits.len());
redact_secrets(&mut line);
assert!(!line.contains("AKIAIOSFODNN7EXAMPLE"));
```

## Build & Test

```bash
cargo build -p secret_redaction
cargo test -p secret_redaction
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`regex_dfas`](../../shared/regex_dfas/README.md) (`shared/regex_dfas`, AGPL-3.0-only)
- [`string-offset`](../../shared/string-offset/README.md) (`shared/string-offset`, AGPL-3.0-only)
- [`warp_core`](../../shared/warp_core/README.md) (`shared/warp_core`, AGPL-3.0-only)
- [`warp_errors`](../../shared/warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)

### Used By

- [`warp_terminal`](../warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warp_terminal_examples`](../examples/README.md) (`WarpTerminal/examples`)

### Notable External Crates

`itertools`, `lazy_static`, `log`, `parking_lot`, `regex`, `regex-automata`

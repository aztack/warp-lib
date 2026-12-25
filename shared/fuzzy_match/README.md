# `fuzzy_match`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Zero-internal-dependency fuzzy string matcher and glob-style wildcard path matcher returning highlighted match indices.**

| Property | Value |
| --- | --- |
| Package | `fuzzy_match` (`v0.1.0`, Rust 2024) |
| Path | `shared/fuzzy_match` |
| License | `AGPL-3.0-only` |
| Targets | `fuzzy_match` (lib) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`fuzzy_match` wraps Skim-style fuzzy scoring (`fuzzy-matcher`) and adds glob-style wildcard matching (`*`, `?`) tuned for CLI command and file path search in `warp_completer`.

## Key Exports

- **`FuzzyMatchResult`**: Contains match score and exact character `indices: Vec<usize>` for UI highlight rendering.
- **Traditional Fuzzy Matching**: `match_indices` (smart-case), `match_indices_case_insensitive`, `match_indices_case_insensitive_ignore_spaces`.
- **Wildcard Path Matching**: `contains_wildcards`, `match_wildcard_pattern`, `match_wildcard_pattern_case_insensitive`.

## Build & Test

```bash
cargo test -p fuzzy_match
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

- [`warp_completer`](../../WarpTerminal/warp_completer/README.md) (`WarpTerminal/warp_completer`)

### Notable External Crates

`fuzzy-matcher`

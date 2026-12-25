# `settings_value`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**SettingsValue trait defining a human-friendly TOML configuration serialization path parallel to serde.**

| Property | Value |
| --- | --- |
| Package | `settings_value` (`v0.1.0`, Rust 2024) |
| Path | `shared/settings_value` |
| License | `AGPL-3.0-only` |
| Targets | `settings_value` (lib), `derive_tests` (test) |
| Cargo Features | `derive` |
| Source Files | 1 Rust files |

## Overview

`settings_value` defines the `SettingsValue` trait (`to_file_value` / `from_file_value`) used across `warpui_core` (e.g., compact `Keystroke` strings like `"cmd-shift-a"`), `settings`, and `warp_core`. Keeping file serialization separate from `serde` lets in-memory/IPC structs keep exact typed representations while user-edited TOML files stay clean and readable.

Enable the `derive` feature to re-export `#[derive(SettingsValue)]` from `settings_value_derive`.

## Build & Test

```bash
cargo test -p settings_value --all-features
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`settings_value_derive`](../settings_value_derive/README.md) (`shared/settings_value_derive`, AGPL-3.0-only)

### Used By

- [`settings`](../settings/README.md) (`shared/settings`)
- [`warp_core`](../warp_core/README.md) (`shared/warp_core`)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`)

### Notable External Crates

`chrono`, `instant`, `schemars`, `serde`, `serde_json`

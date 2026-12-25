# `warpui_extras`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Cross-platform OS secure credential storage (Keychain / Secret Service / Windows Credential Manager) and user-preference persistence backends.**

| Property | Value |
| --- | --- |
| Package | `warpui_extras` (`v0.0.0`, Rust 2024) |
| Path | `shared/warpui_extras` |
| License | `AGPL-3.0-only` |
| Targets | `warpui_extras` (lib) |
| Cargo Features | `default`, `secure_storage`, `test-util`, `user_preferences`, `user_preferences-file`, `user_preferences-toml` |
| Source Files | 14 Rust files |

## Overview

`warpui_extras` extends `warpui_core` with two feature-gated persistence subsystems:

1. **`secure_storage`** (feature `secure_storage`):
   - **macOS**: Keychain via `security-framework`.
   - **Linux**: Freedesktop Secret Service (D-Bus `secret-service`).
   - **Windows**: Windows Credential Manager / DPAPI.
   - **Fallback/Testing**: `noop` and `unavailable` backends.
2. **`user_preferences`** (features `user_preferences`, `user_preferences-file`, `user_preferences-toml`):
   - Backends for macOS `NSUserDefaults` (`user_defaults.rs`), Windows Registry (`registry_backed.rs`), TOML files (`toml_backed.rs`), JSON files (`file_backed.rs`), browser `localStorage` (`local_storage.rs`), and `in_memory.rs` for tests.

## Build & Test

```bash
cargo test -p warpui_extras --all-features
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`warp_errors`](../warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

- [`settings`](../settings/README.md) (`shared/settings`)
- [`warp_core`](../warp_core/README.md) (`shared/warp_core`)

### Notable External Crates

`anyhow`, `async-channel`, `gloo-storage`, `log`, `objc2`, `objc2-foundation`, `ouroboros`, `rand`, `ring`, `secret-service`, `security-framework`, `serde` (+7 more)

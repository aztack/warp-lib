# `warp_errors`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Explicit structured error reporting macros (report_error!, report_if_error!), contextual error tagging, and optional Sentry integration.**

| Property | Value |
| --- | --- |
| Package | `warp_errors` (`v0.0.0`, Rust 2024) |
| Path | `shared/warp_errors` |
| License | `AGPL-3.0-only` |
| Targets | `warp_errors` (lib) |
| Cargo Features | `crash_reporting`, `reqwest-errors`, `tokio-errors`, `websocket-errors` |
| Source Files | 6 Rust files |

## Overview

`warp_errors` provides Warp's workspace-wide explicit error reporting contract so errors are never silently swallowed. Any crate can attach structured context and register expected vs unexpected error classes via `inventory` without pulling in heavy app code.

## Key Exports & Macros

- **`report_error!` / `report_if_error!`**: Structured logging and optional crash-reporting (behind `crash_reporting` feature) controlled by `ReportErrorLogMode`.
- **`ErrorExt` & `AnyhowErrorExt`**: Ergonomic error tagging and `with_error_context` scoping.
- **`register_error!` / `ErrorRegistration`**: Compile-time error classification via `inventory::submit`.
- **Optional Adapters**: Feature-gated helpers for `reqwest-errors`, `tokio-errors`, and `websocket-errors`.

## Build & Test

```bash
cargo test -p warp_errors
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`websocket`](../websocket/README.md) (`shared/websocket`, AGPL-3.0-only)

### Used By

- [`asset_cache`](../asset_cache/README.md) (`shared/asset_cache`)
- [`command`](../command/README.md) (`shared/command`)
- [`secret_redaction`](../../WarpTerminal/secret_redaction/README.md) (`WarpTerminal/secret_redaction`)
- [`settings`](../settings/README.md) (`shared/settings`)
- [`sum_tree`](../sum_tree/README.md) (`shared/sum_tree`)
- [`warp_core`](../warp_core/README.md) (`shared/warp_core`)
- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warp_util`](../warp_util/README.md) (`shared/warp_util`)
- [`warpui`](../../WarpUI/warpui/README.md) (`WarpUI/warpui`)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`)
- [`warpui_extras`](../warpui_extras/README.md) (`shared/warpui_extras`)

### Notable External Crates

`anyhow`, `http`, `inventory`, `log`, `reqwest`, `sentry`, `tokio`

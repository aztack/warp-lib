# `warp_core`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Core shared domain types, OS/app paths, execution mode (local vs cloud), safe structured logging, telemetry macros, theme primitives, and session identifiers.**

| Property | Value |
| --- | --- |
| Package | `warp_core` (`v0.0.0`, Rust 2024) |
| Path | `shared/warp_core` |
| License | `AGPL-3.0-only` |
| Targets | `warp_core` (lib) |
| Cargo Features | `integration_tests`, `local_fs`, `release_bundle`, `standalone`, `test-util` |
| Source Files | 37 Rust files |

## Overview

`warp_core` is the central shared runtime crate depended on by `warp_editor`, `vim`, `warp_terminal`, `warp_completer`, `secret_redaction`, `warp_cli`, and `warp_isolation_platform`. It centralizes cross-cutting primitives so higher-level engines stay decoupled from the main desktop binary.

## Key Modules

| Module | Responsibility |
| --- | --- |
| `app_id.rs` & `session_id.rs` | Strongly-typed `AppId` and `SessionId` identifiers |
| `channel/` | Release channel state & config (dev / preview / stable / oss) |
| `execution_mode.rs` | Local vs cloud runtime mode detection |
| `paths.rs` & `operating_system_info.rs` | Cross-platform app config/cache/data directories and OS metadata |
| `safe_log/` & `telemetry/` | Privacy-safe logging macros (`safe_info!`, `safe_warn!`, `safe_error!`) and telemetry plumbing |
| `ui/` | Shared theme/color/fill definitions used across GUI & editor rendering |
| `r#async/` & `interval_timer.rs` & `sync_queue.rs` | Debouncer, periodic timers, and bounded sync queues |
| `command.rs` & `semantic_selection.rs` | `ExitCode`, command metadata, and word/semantic selection rules |
| `context_flag.rs` & `user_preferences.rs` | Action keymap context flags and preference accessors |

## Build & Test

```bash
cargo test -p warp_core
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`settings`](../settings/README.md) (`shared/settings`, AGPL-3.0-only)
- [`settings_value`](../settings_value/README.md) (`shared/settings_value`, AGPL-3.0-only)
- [`string-offset`](../string-offset/README.md) (`shared/string-offset`, AGPL-3.0-only)
- [`warp_errors`](../warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)
- [`warp_features`](../warp_features/README.md) (`shared/warp_features`, AGPL-3.0-only)
- [`warp_util`](../warp_util/README.md) (`shared/warp_util`, AGPL-3.0-only)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)
- [`warpui_extras`](../warpui_extras/README.md) (`shared/warpui_extras`, AGPL-3.0-only)
- [`websocket`](../websocket/README.md) (`shared/websocket`, AGPL-3.0-only)

### Used By

- [`secret_redaction`](../../WarpTerminal/secret_redaction/README.md) (`WarpTerminal/secret_redaction`)
- [`vim`](../../WarpEditor/vim/README.md) (`WarpEditor/vim`)
- [`warp_cli`](../warp_cli/README.md) (`shared/warp_cli`)
- [`warp_completer`](../../WarpTerminal/warp_completer/README.md) (`WarpTerminal/warp_completer`)
- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)
- [`warp_isolation_platform`](../isolation_platform/README.md) (`shared/isolation_platform`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)

### Notable External Crates

`anyhow`, `async-broadcast`, `cfg-if`, `chrono`, `command-corrections`, `concat-idents`, `dashmap`, `directories`, `dirs`, `enum-iterator`, `futures`, `futures-lite` (+26 more)

# `command`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Cross-platform blocking and async subprocess launcher that prevents Windows console window flashing and handles Unix/WSL/Windows process groups.**

| Property | Value |
| --- | --- |
| Package | `command` (`v0.1.0`, Rust 2024) |
| Path | `shared/command` |
| License | `AGPL-3.0-only` |
| Targets | `command` (lib) |
| Cargo Features | `test-util` |
| Source Files | 6 Rust files |

## Overview

`command` wraps `std::process::Command` and `async_process::Command` with OS-specific safety defaults — most critically setting Windows `CREATE_NO_WINDOW` so background helper invocations never flash an empty console window, plus Win32 Job Object cleanup and WSL path/command helpers.

## Modules

- **`blocking`**: Synchronous subprocess builder mirroring `std::process::Command`.
- **`r#async`**: Async subprocess builder built on `async-process`.
- **`unix` / `windows` / `wsl`**: Platform-specific process group, Job Object, and WSL execution helpers.

## Build & Test

```bash
cargo test -p command
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`warp_errors`](../warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)

### Used By

- [`local_control`](../local_control/README.md) (`shared/local_control`)
- [`warp_completer`](../../WarpTerminal/warp_completer/README.md) (`WarpTerminal/warp_completer`)
- [`warp_isolation_platform`](../isolation_platform/README.md) (`shared/isolation_platform`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warp_util`](../warp_util/README.md) (`shared/warp_util`)
- [`warpui`](../../WarpUI/warpui/README.md) (`WarpUI/warpui`)

### Notable External Crates

`anyhow`, `async-process`, `futures-lite`, `lazy_static`, `libc`, `log`, `thiserror`, `win32job`, `windows`

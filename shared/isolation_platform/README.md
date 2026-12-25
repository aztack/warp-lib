# `warp_isolation_platform`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Runtime sandbox environment detection (Docker, Docker Sandbox, Kubernetes, Namespace) and workload identity token issuance.**

| Property | Value |
| --- | --- |
| Package | `warp_isolation_platform` (`v0.1.0`, Rust 2024) |
| Path | `shared/isolation_platform` |
| License | `AGPL-3.0-only` |
| Targets | `warp_isolation_platform` (lib) |
| Cargo Features | None |
| Source Files | 5 Rust files |

## Overview

`warp_isolation_platform` (`shared/isolation_platform`) detects whether a process is executing inside an isolated container/sandbox environment and retrieves platform-issued workload identity tokens when available. Used by `warp_terminal` on Linux/FreeBSD and container workflows.

## Key Exports

- **`IsolationPlatformType`**: `Docker`, `DockerSandbox`, `Kubernetes`, `Namespace` (and env override via `WARP_ISOLATION_PLATFORM`).
- **`detect() -> Option<IsolationPlatformType>`**: Cached (`OnceLock`) runtime environment probe.
- **`workload_token_available()` & `issue_workload_token()`**: Obtains a `WorkloadToken` with expiration metadata.

## Build & Test

```bash
cargo test -p warp_isolation_platform
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`command`](../command/README.md) (`shared/command`, AGPL-3.0-only)
- [`warp_core`](../warp_core/README.md) (`shared/warp_core`, AGPL-3.0-only)

### Used By

- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)

### Notable External Crates

`anyhow`, `base64`, `chrono`, `log`, `serde`, `serde_json`, `thiserror`

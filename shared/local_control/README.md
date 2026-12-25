# `local_control`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**UI-agnostic IPC protocol, instance discovery, scoped credential broker, and selector model for local Warp automation (warpctrl).**

| Property | Value |
| --- | --- |
| Package | `local_control` (`v0.0.0`, Rust 2024) |
| Path | `shared/local_control` |
| License | `AGPL-3.0-only` |
| Targets | `local_control` (lib) |
| Cargo Features | None |
| Source Files | 8 Rust files |

## Overview

`local_control` defines the shared wire protocol, instance registry, target selectors (window / tab / pane / session), action catalog, and scoped token authentication used by local CLI controllers to drive running Warp instances over a local control endpoint.

## Key Modules

- **`protocol.rs`**: `PROTOCOL_VERSION`, request/response envelopes (`Action`, `ControlResponse`, `ControlError`, `ErrorCode`).
- **`discovery.rs`**: `InstanceId`, `InstanceRecord`, `ControlEndpoint` registration & lookup.
- **`selectors.rs` & `selection.rs`**: `WindowSelector`, `TabSelector`, `PaneSelector`, `SessionSelector`, `TargetSelector`.
- **`auth.rs`**: `AuthToken`, `CredentialRequest`, `CredentialGrant`, `ScopedCredential`.
- **`catalog.rs` & `client.rs`**: Action capability metadata and HTTP/local control client.

## Build & Test

```bash
cargo test -p local_control
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`command`](../command/README.md) (`shared/command`, AGPL-3.0-only)

### Used By

- [`warp_cli`](../warp_cli/README.md) (`shared/warp_cli`)

### Notable External Crates

`base64`, `chrono`, `libc`, `rand`, `reqwest`, `serde`, `serde_json`, `thiserror`, `uuid`

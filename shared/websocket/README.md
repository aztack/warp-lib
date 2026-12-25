# `websocket`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Unified native (async-tungstenite + HTTP proxy support) and WASM WebSocket abstraction compatible with graphql-ws-client.**

| Property | Value |
| --- | --- |
| Package | `websocket` (`v0.1.0`, Rust 2024) |
| Path | `shared/websocket` |
| License | `AGPL-3.0-only` |
| Targets | `websocket` (lib) |
| Cargo Features | None |
| Source Files | 5 Rust files |

## Overview

`websocket` exposes a single async `WebSocket` `Stream` + `Sink` interface across native platforms (`async-tungstenite` + `rustls` + system HTTP/HTTPS proxy tunneling in `proxy.rs`) and WebAssembly (`ws_stream_wasm`), implementing `graphql_ws_client::websockets::WebsocketMessage`.

## Key Modules & Exports

- **`WebSocket`**, **`Message`**, **`Error`**, **`Sink`**, **`Stream`**: Cross-target WebSocket primitives.
- **`proxy.rs`**: HTTP CONNECT proxy negotiation for corporate environments.
- **`connect_error_http_response`**: Extracts HTTP handshake status/headers on connection failure.

## Build & Test

```bash
cargo test -p websocket
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

- [`warp_core`](../warp_core/README.md) (`shared/warp_core`)
- [`warp_errors`](../warp_errors/README.md) (`shared/warp_errors`)

### Notable External Crates

`anyhow`, `async-tungstenite`, `base64`, `cfg-if`, `futures`, `futures-util`, `graphql-ws-client`, `http`, `http-body-util`, `hyper`, `hyper-util`, `itertools` (+10 more)

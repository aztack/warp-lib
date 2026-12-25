# `websocket`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**统一原生（async-tungstenite + 企业代理隧道）与 WASM 的异步 WebSocket 封装，兼容 graphql-ws-client。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `websocket`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/websocket` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `websocket` (lib) |
| Cargo Features | 无 |
| 源码规模 | 5 个 Rust 源文件 |

## 概述

`websocket` 为原生平台（基于 `async-tungstenite` + `rustls`，并在 `proxy.rs` 中支持 HTTP CONNECT 代理）与 WASM（`ws_stream_wasm`）提供一致的异步 `WebSocket` 流/汇接口，并实现 `graphql_ws_client::websockets::WebsocketMessage`。

## 核心导出

- **`WebSocket`**、**`Message`**、**`Error`**、**`Sink`**、**`Stream`**：跨端 WebSocket 读写类型。
- **`proxy.rs`**：系统代理穿透支持。
- **`connect_error_http_response`**：握手失败时提取 HTTP 响应信息以便诊断。

## 构建与测试

```bash
cargo test -p websocket
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`）
- [`warp_errors`](../warp_errors/README.zh.md)（`shared/warp_errors`）

### 主要第三方依赖

`anyhow`、`async-tungstenite`、`base64`、`cfg-if`、`futures`、`futures-util`、`graphql-ws-client`、`http`、`http-body-util`、`hyper`、`hyper-util`、`itertools` 等共 22 个外部依赖

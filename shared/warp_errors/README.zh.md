# `warp_errors`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**工作区统一显式错误上报宏（report_error! / report_if_error!）、上下文错误标注与可选 Sentry 接入层。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_errors`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/warp_errors` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_errors` (lib) |
| Cargo Features | `crash_reporting`、`reqwest-errors`、`tokio-errors`、`websocket-errors` |
| 源码规模 | 6 个 Rust 源文件 |

## 概述

`warp_errors` 为整个工作区提供统一的显式错误记录与分类上报机制，防止错误被静默吞掉。各个底层库无需依赖主程序即可通过宏附加结构化上下文并按需对接崩溃上报。

## 核心导出

- **`report_error!` / `report_if_error!`**：按 `ReportErrorLogMode` 输出日志，开启 `crash_reporting` feature 时可联动 Sentry。
- **`ErrorExt` 与 `AnyhowErrorExt`**：扩展方法与 `with_error_context` 作用域上下文注入。
- **`register_error!` / `ErrorRegistration`**：基于 `inventory` 的编译期错误类别注册。
- **可选适配 Features**：`reqwest-errors`、`tokio-errors`、`websocket-errors`。

## 构建与测试

```bash
cargo test -p warp_errors
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`websocket`](../websocket/README.zh.md)（`shared/websocket`，AGPL-3.0-only）

### 被以下包依赖

- [`asset_cache`](../asset_cache/README.zh.md)（`shared/asset_cache`）
- [`command`](../command/README.zh.md)（`shared/command`）
- [`secret_redaction`](../../WarpTerminal/secret_redaction/README.zh.md)（`WarpTerminal/secret_redaction`）
- [`settings`](../settings/README.zh.md)（`shared/settings`）
- [`sum_tree`](../sum_tree/README.zh.md)（`shared/sum_tree`）
- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`）
- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warp_util`](../warp_util/README.zh.md)（`shared/warp_util`）
- [`warpui`](../../WarpUI/warpui/README.zh.md)（`WarpUI/warpui`）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`）
- [`warpui_extras`](../warpui_extras/README.zh.md)（`shared/warpui_extras`）

### 主要第三方依赖

`anyhow`、`http`、`inventory`、`log`、`reqwest`、`sentry`、`tokio`

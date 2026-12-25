# `local_control`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**与 UI 解耦的本地控制协议库：实例发现、目标选择器（窗口/标签/分屏/会话）、作用域凭据鉴权与本地 IPC 客户端。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `local_control`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/local_control` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `local_control` (lib) |
| Cargo Features | 无 |
| 源码规模 | 8 个 Rust 源文件 |

## 概述

`local_control` 定义了本地控制端（如 CLI 工具）与运行中终端实例通信所需的完整线缆协议、实例发现记录、动作目录、层级目标选择器与细粒度令牌校验规则，不依赖任何图形界面代码。

## 主要模块

- **`protocol.rs`**：协议版本、`Action`、`ControlResponse`、`ControlError` 与统一错误码。
- **`discovery.rs`**：运行实例注册、发现记录（`InstanceRecord`）与控制端点地址。
- **`selectors.rs` & `selection.rs`**：窗口、标签页、分屏与会话选择器（`TargetSelector`）。
- **`auth.rs`**：短生命周期与作用域受限的凭据授权模型（`ScopedCredential`）。
- **`catalog.rs` & `client.rs`**：能力目录元数据与本地控制客户端。

## 构建与测试

```bash
cargo test -p local_control
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`command`](../command/README.zh.md)（`shared/command`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_cli`](../warp_cli/README.zh.md)（`shared/warp_cli`）

### 主要第三方依赖

`base64`、`chrono`、`libc`、`rand`、`reqwest`、`serde`、`serde_json`、`thiserror`、`uuid`

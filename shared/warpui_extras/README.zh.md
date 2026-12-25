# `warpui_extras`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**跨平台系统安全凭据存储（macOS Keychain / Linux Secret Service / Windows 凭据管理器）与多后端用户偏好持久化库。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warpui_extras`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/warpui_extras` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warpui_extras` (lib) |
| Cargo Features | `default`、`secure_storage`、`test-util`、`user_preferences`、`user_preferences-file`、`user_preferences-toml` |
| 源码规模 | 14 个 Rust 源文件 |

## 概述

`warpui_extras` 在 `warpui_core` 之上提供两大按 Cargo feature 裁剪的持久化子系统：

1. **`secure_storage`**（feature `secure_storage`）：
   - **macOS**：原生 Keychain（`security-framework`）。
   - **Linux**：Freedesktop Secret Service（`secret-service`）。
   - **Windows**：系统凭据库 / DPAPI。
   - **测试与降级**：`noop` 与 `unavailable` 后端。
2. **`user_preferences`**（features `user_preferences` / `user_preferences-file` / `user_preferences-toml`）：
   - 同时支持 macOS `NSUserDefaults`、Windows 注册表、TOML 文件、JSON 文件、WASM `localStorage` 与内存测试后端（`in_memory.rs`）。

## 构建与测试

```bash
cargo test -p warpui_extras --all-features
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`warp_errors`](../warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

- [`settings`](../settings/README.zh.md)（`shared/settings`）
- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`）

### 主要第三方依赖

`anyhow`、`async-channel`、`gloo-storage`、`log`、`objc2`、`objc2-foundation`、`ouroboros`、`rand`、`ring`、`secret-service`、`security-framework`、`serde` 等共 19 个外部依赖

# `settings_value`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**定义 SettingsValue trait，为面向用户的 TOML 配置文件提供独立于 serde 的友好序列化通道。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `settings_value`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/settings_value` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `settings_value` (lib)、`derive_tests` (test) |
| Cargo Features | `derive` |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`settings_value` 定义了 `SettingsValue` trait（`to_file_value` / `from_file_value`），让内部内存/协议结构体可继续保留完整 `serde` 格式，同时面向用户手写的 TOML 配置保持简洁可读（例如 `warpui_core::keymap::Keystroke` 在 TOML 中写为 `"cmd-shift-a"`）。

开启 `derive` feature 后会同时重导出 `settings_value_derive::SettingsValue`。

## 构建与测试

```bash
cargo test -p settings_value --all-features
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`settings_value_derive`](../settings_value_derive/README.zh.md)（`shared/settings_value_derive`，AGPL-3.0-only）

### 被以下包依赖

- [`settings`](../settings/README.zh.md)（`shared/settings`）
- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`）

### 主要第三方依赖

`chrono`、`instant`、`schemars`、`serde`、`serde_json`

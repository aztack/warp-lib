# `settings`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**声明式配置注册宏、响应式 SettingsManager、JSON Schema 导出与本地/安全存储路由层。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `settings`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/settings` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `settings` (lib) |
| Cargo Features | `integration_tests` |
| 源码规模 | 6 个 Rust 源文件 |

## 概述

`settings` 基于 `settings_value`、`warpui_extras` 与 `inventory` 构建了声明式配置中心。每个配置项只需在一处声明 TOML 路径（如 `appearance.text.font_name`）、默认值、支持平台与同步策略，运行期即可被 `SettingsManager` 自动发现并生成校验 Schema。

## 主要模块与类型

- **`manager.rs`**：`SettingsManager` —— 响应式配置管理器，统一分发 `SettingChangeEvent` 并将公开偏好、私有偏好与安全配置路由到对应存储后端。
- **`macros.rs` & `registration.rs`**：基于 `inventory` 的声明式配置注册宏与 `SettingSection` 分组。
- **`schema.rs`**：基于 `schemars` 自动导出全部已注册配置的 JSON Schema。

## 构建与测试

```bash
cargo test -p settings
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`settings_value`](../settings_value/README.zh.md)（`shared/settings_value`，AGPL-3.0-only）
- [`warp_errors`](../warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）
- [`warp_features`](../warp_features/README.zh.md)（`shared/warp_features`，AGPL-3.0-only）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）
- [`warpui_extras`](../warpui_extras/README.zh.md)（`shared/warpui_extras`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`）

### 主要第三方依赖

`anyhow`、`concat-idents`、`inventory`、`log`、`schemars`、`serde`、`serde_json`

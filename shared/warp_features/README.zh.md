# `warp_features`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**零内部依赖的运行时特性开关注册表，基于无锁原子数组读取，支持多渠道分级开关、用户偏好覆写与线程局部测试守卫。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_features`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/warp_features` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_features` (lib) |
| Cargo Features | `integration_tests`、`test-util` |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`warp_features` 实现了编译期枚举、运行期可动态切换的 `FeatureFlag` 体系。读取开关只需一次无锁原子读（`FLAG_STATES`），并支持用户偏好覆写（`USER_PREFERENCE_MAP`）及测试期线程局部覆写（`test-util` feature）。

## 独立宿主初始化说明

在 debug 构建下，首次检查任意 `FeatureFlag::is_enabled()` 前必须先调用一次 `warp_features::mark_initialized()`。单独复用 `warp_editor` 或 `warp_terminal` 时，可在 `main()` 开头添加：

```rust
for flag in warp_features::RELEASE_FLAGS {
    flag.set_enabled(true);
}
warp_features::mark_initialized();
```

## 核心导出

- **`FeatureFlag`**：提供 `is_enabled()`、`set_enabled(bool)`、`set_user_preference(bool)` 与描述查询。
- **渠道常量组**：`DEBUG_FLAGS`、`LOCAL_FLAGS`、`DOGFOOD_FLAGS`、`PREVIEW_FLAGS`、`RELEASE_FLAGS`。
- **`mark_initialized()`**：标记全局特性开关初始化完成。

## 构建与测试

```bash
cargo test -p warp_features
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

- [`settings`](../settings/README.zh.md)（`shared/settings`）
- [`warp_cli`](../warp_cli/README.zh.md)（`shared/warp_cli`）
- [`warp_completer`](../../WarpTerminal/warp_completer/README.zh.md)（`WarpTerminal/warp_completer`）
- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`）
- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）
- [`warp_editor_examples`](../../WarpEditor/examples/README.zh.md)（`WarpEditor/examples`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warp_terminal_examples`](../../WarpTerminal/examples/README.zh.md)（`WarpTerminal/examples`）

### 主要第三方依赖

`enum-iterator`

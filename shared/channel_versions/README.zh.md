# `channel_versions`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**零内部依赖的发布渠道版本解析、比较、覆写规则与更新日志序列化工具包。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `channel_versions`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/channel_versions` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `channel_versions` (lib)、`apply_overrides` (bin)、`version_compare` (bin) |
| Cargo Features | `cli`、`default` |
| 源码规模 | 4 个 Rust 源文件 |

## 概述

`channel_versions` 定义了 `dev` / `preview` / `stable` 三通道版本清单格式，提供带内存缓存（`MemoMap`）的日期型版本号解析与大小比较、渠道版本覆写（`overrides`）及结构化更新日志数据模型，并在默认 `cli` feature 下附带 `apply_overrides` 和 `version_compare` 两个命令行工具。

## 核心导出

- **`ChannelVersions`**、**`ChannelVersion`**、**`VersionInfo`**、**`ParsedVersion`**：通道清单与版本号解析/比较。
- **`ChannelChangelogs`**、**`Changelog`**、**`Section`**、**`MarkdownSection`**：更新日志结构。
- **`overrides`**：渠道版本强制覆写逻辑。

## 构建与测试

```bash
cargo test -p channel_versions
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）

### 主要第三方依赖

`anyhow`、`chrono`、`clap`、`lazy_static`、`memo-map`、`regex`、`serde`、`serde_json`

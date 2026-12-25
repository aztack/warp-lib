# `asset_cache`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**为 warpui_core::AssetCache 提供异步 HTTP URL 拉取、本地磁盘持久化缓存与安全 base64 data-URI 解码器。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `asset_cache`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/asset_cache` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `asset_cache` (lib) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`asset_cache` 扩展了 `warpui_core` 的资源缓存框架，补齐基于 `reqwest` 的远端资源下载、基于 `async-fs` 的磁盘持久化缓存，以及上限 16 MiB（`MAX_DATA_URI_PAYLOAD_BYTES`）的内联 `data:` URI 解码能力，供 `warp_editor` 渲染 Markdown 与 Notebook 图片使用。

## 核心导出

- **`url_source(url)`**：仅内存缓存的异步 URL 拉取源。
- **`url_source_with_persistence(url, dir)`**：带本地磁盘持久化的异步 URL 拉取源。
- **`data_uri_source(uri)`** 与 **`data_uri_exceeds_limit`**：带体积保护的内联 base64 图片解码。
- **`AssetCacheExt`**：挂在 `AssetCache` 上的便捷扩展 trait。

## 构建与测试

```bash
cargo test -p asset_cache
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`warp_errors`](../warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）

### 主要第三方依赖

`anyhow`、`async-compat`、`async-fs`、`base64`、`bytes`、`cfg-if`、`futures`、`log`、`reqwest`、`url`

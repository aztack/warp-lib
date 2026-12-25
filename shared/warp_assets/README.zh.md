# `warp_assets`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**基于 rust-embed 的编译期静态资源包（SVG 图标与内置素材），实现 warpui_core::AssetProvider 接口。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_assets`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/warp_assets` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_assets` (lib) |
| Cargo Features | `standalone` |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`warp_assets` 通过 `rust-embed::RustEmbed` 将内置 SVG 图标与素材目录（`assets/bundled/`）直接嵌入编译产物，并实现 `warpui_core::AssetProvider` 供 `warp_terminal` 与界面组件按路径读取。

在 `warp-lib` 中，素材已独立复制到 `shared/warp_assets/assets/`，不再依赖上游 `app/` 目录；开启 `standalone` feature 可裁剪 `async/**` 非必需资源以缩小 CLI 体积。

## 使用示例

```rust
use warpui_core::AssetProvider;
let bytes = warp_assets::Assets.get("bundled/svg/check-thick.svg")?;
assert!(!bytes.is_empty());
```

## 构建与测试

```bash
cargo build -p warp_assets
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）

### 主要第三方依赖

`anyhow`、`rust-embed`

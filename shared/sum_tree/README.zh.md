# `sum_tree`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**持久化写时复制 B-tree（SumTree），支持多维度幺半群（Monoid）摘要聚合与 O(log n) 游标定位。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `sum_tree`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/sum_tree` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `sum_tree` (lib) |
| Cargo Features | `test-util` |
| 源码规模 | 2 个 Rust 源文件 |

## 概述

`sum_tree` 实现了基于 `Arc<Node<T>>` 的不可变持久化 B-tree。整树克隆复杂度为 O(1)，修改时仅沿根到叶的 O(log n) 路径做路径复制并共享其余子树。

它是 `warp_editor` 富文本 Rope 缓冲区的底层引擎（同一棵树同时维护字节、字符、行、块数量、超链接计数等多维摘要），也被 `warpui_core` 与 `warpui` 直接复用。

## 核心 Trait 与类型

- **`Item`**：为节点元素关联可累加的 `Summary` 摘要类型。
- **`KeyedItem`**：在 `Item` 基础上定义有序 `Key` 维度，支持键排序集合。
- **`Dimension<'a, Summary>`**：从总摘要中投影出单一可检索维度（如 `CharOffset`、`ByteOffset`、`BlockCount`）。
- **`SumTree<T>`**：支持 `push`、`append`、批量有序 `edit`、切片与 O(1) `summary()`。
- **`Cursor` 与 `FilterCursor`**：按任意维度配合 `SeekBias::Left` / `Right` 实现 O(log n) 跳转与过滤遍历。

## 构建与测试

```bash
cargo test -p sum_tree
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`warp_errors`](../warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）
- [`warpui`](../../WarpUI/warpui/README.zh.md)（`WarpUI/warpui`）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`）

### 主要第三方依赖

`arrayvec`、`log`

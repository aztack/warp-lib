# `string-offset`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**零内部依赖的强类型文本坐标原语库：CharOffset、ByteOffset、StringRange 与 CharCounter。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `string-offset`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/string-offset` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `string_offset` (lib) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`string-offset` 通过编译期强类型区分 UTF-8 字节位置与 Unicode 字符位置，彻底避免 `warpui_core`、`warp_editor`、`vim`、`warp_terminal` 与 `secret_redaction` 之间混用字节/字符索引导致的越界或中文偏移错位。

## 核心类型

- **`CharOffset`** 与 **`ByteOffset`**：围绕 `usize` 的强类型封装，提供 `zero()`、`as_usize()`、`empty_range()`、`add_signed(isize)`、`range(Range<usize>)`、算术运算、内存统计（`GetSize`）及 `serde` 序列化。
- **`StringRange`**：同时记录 `char_range` 与 `byte_range`，方便 `secret_redaction` 等模块一次扫描即可兼顾字符串切片与 UI 列定位。
- **`CharCounter`**：在单遍流式扫描中增量换算字节与字符偏移。

## 使用示例

```rust
use string_offset::{ByteOffset, CharOffset};

let start = CharOffset::from(1);
let end = start.add_signed(12);
assert_eq!(end.as_usize(), 13);
let _b = ByteOffset::zero();
```

## 构建与测试

```bash
cargo test -p string-offset
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

- [`secret_redaction`](../../WarpTerminal/secret_redaction/README.zh.md)（`WarpTerminal/secret_redaction`）
- [`vim`](../../WarpEditor/vim/README.zh.md)（`WarpEditor/vim`）
- [`warp_completer`](../../WarpTerminal/warp_completer/README.zh.md)（`WarpTerminal/warp_completer`）
- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`）
- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）
- [`warp_editor_examples`](../../WarpEditor/examples/README.zh.md)（`WarpEditor/examples`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`）

### 主要第三方依赖

`get-size`、`num-traits`、`serde`

# `ipynb_parser`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**只读 Jupyter Notebook（.ipynb）解析器，将 Markdown 单元格、代码单元格及已保存输出转换为 FormattedText。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `ipynb_parser`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/ipynb_parser` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `ipynb_parser` (lib) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`ipynb_parser` 将标准 Jupyter Notebook（`.ipynb` JSON）转换为 `markdown_parser::FormattedText`，使 `warp_editor` 可直接只读展示笔记本中的文档单元、代码块与历史运行输出（不执行内核）。

## 核心导出

- **`ipynb_to_formatted_text`**：解析各类单元格与输出块为富文本 `FormattedText`。
- **`raw_fallback_formatted_text`**：当 JSON 损坏时回退为原始纯文本展示。
- **`IpynbError`**：结构化解析错误类型。

## 构建与测试

```bash
cargo test -p ipynb_parser
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`markdown_parser`](../markdown_parser/README.zh.md)（`shared/markdown_parser`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）

### 主要第三方依赖

`serde`、`serde_json`、`thiserror`

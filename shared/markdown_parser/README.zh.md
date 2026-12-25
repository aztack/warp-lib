# `markdown_parser`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**零内部依赖的 Markdown 与 HTML 解析器，输出 Warp 统一富文本中间表示 FormattedText 及流式增量 Delta。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `markdown_parser`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/markdown_parser` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `markdown_parser` (lib) |
| Cargo Features | 无 |
| 源码规模 | 4 个 Rust 源文件 |

## 概述

`markdown_parser` 将 Markdown（支持标题、YAML Frontmatter、嵌套有序/无序/任务列表、代码块、GFM 表格、行内样式、链接与图片）及 HTML 片段（基于 `html5ever`）解析为与 UI 框架解耦的 `FormattedText` 结构，同时供 `warpui_core`、`warp_editor` 与 `ipynb_parser` 消费。

## 核心模块与导出

| 模块 / 函数 | 说明 |
| --- | --- |
| `parse_markdown` | 将完整 Markdown 文本解析为 `Result<FormattedText>` |
| `parse_markdown_with_gfm_tables` | 开启 GFM 表格解析（`FormattedTable`） |
| `parse_inline_markdown` | 解析单行内粗体、斜体、删除线、行内代码与超链接 |
| `html_parser::parse_html` | 将 HTML 内容转换为 `FormattedText` |
| `compute_formatted_text_delta` | 计算前后两帧 `FormattedText` 的公共前缀与变更后缀（`FormattedTextDelta`），适合流式大模型输出增量刷新 |

## 使用示例

```rust
use markdown_parser::parse_markdown;

let doc = parse_markdown("# 标题

- **加粗** 项与 [链接](https://warp.dev)")?;
assert!(!doc.lines.is_empty());
```

## 构建与测试

```bash
cargo test -p markdown_parser
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

- [`ipynb_parser`](../ipynb_parser/README.zh.md)（`shared/ipynb_parser`）
- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）
- [`warp_editor_examples`](../../WarpEditor/examples/README.zh.md)（`WarpEditor/examples`）
- [`warpui`](../../WarpUI/warpui/README.zh.md)（`WarpUI/warpui`）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`）

### 主要第三方依赖

`anyhow`、`enum-iterator`、`html5ever`、`itertools`、`markup5ever_rcdom`、`nom`、`serde_yaml`

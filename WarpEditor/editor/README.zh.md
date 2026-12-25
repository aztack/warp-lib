# `warp_editor`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**基于 SumTree B-tree Rope 的富文本与代码编辑器引擎，支持 1-indexed 锚点多光标、免拷贝 lazy-DFA 正则搜索、Histogram 增量 diff、Undo/Redo 与虚拟化视口排版。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_editor`（`v0.1.0`，Rust 2024） |
| 目录路径 | `WarpEditor/editor` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_editor` (lib)、`buffer_bench` (bench)、`char_cell_bench` (bench)、`text_layout_bench` (bench) |
| Cargo Features | `test-util` |
| 源码规模 | 59 个 Rust 源文件 |

## 概述

`warp_editor`（位于 `WarpEditor/editor`）是 Warp 的核心富文本、Markdown、Jupyter Notebook 与代码编辑引擎。它不依赖连续 `String`，而是将带样式文本、块级标记（标题、列表、代码块、表格、Mermaid 图、内嵌组件）和超链接信息存储在持久化 **B-tree Rope（`sum_tree::SumTree`）** 中，支持 O(log n) 定位与低成本快照克隆。

## 核心架构与运行机制

1. **SumTree Rope 与 1-indexed 锚点坐标（`content/buffer.rs`、`content/anchor.rs`）**：
   - 首个可编辑字符位于 `CharOffset(1)`（`CharOffset(0)` 为起始块标记）。
   - 光标、选区、装饰与搜索命中全部由 `Anchor` 追踪，在批量替换或多光标插入后自动偏移而不失效。
2. **统一编辑协议 `CoreEditorModel`（`model.rs`）**：
   - 协调 `Buffer`、`BufferSelectionModel`、`SelectionModel` 与 `RenderState` 四大实体模型。
   - 所有内容修改经由 `update_content` 触发同步版本号回调（`on_buffer_version_updated`），内置 `InsertAtCharOffsetRanges` 批量编辑与完整事务级 `undo`/`redo`。
3. **非连续 Rope 上的 Lazy-DFA 正则搜索（`content/find.rs`、`search.rs`）**：
   - 直接在 `SumTree` 分片迭代器上运行 `regex_automata::hybrid::dfa::DFA`，无需将数 MB 文档拼接成连续字符串，并定期 `yield` 支持异步取消。
4. **基于 Histogram Diff 的增量文件重载（`content/diff.rs`）**：
   - `text_diff(old, new)` 使用 `imara_diff` 计算最小行级补丁，经 `to_char_offset_edits` 转换为 1-indexed `CharOffset` 增量编辑，外部文件更新时不会清空撤销栈或丢光标。
5. **文档大纲索引与多格式导出（`content/outline.rs`、`content/markdown.rs`）**：
   - `outline_blocks()` 直接利用 `SumTree` 块计数摘要快速扫描目录结构。
   - 支持 Markdown 双向解析/导出（`from_formatted_text` / `to_markdown`）、HTML 导出（`ranges_as_html`）及 `.ipynb` 只读渲染。
6. **虚拟化 GPU 视口与 Vim 集成（`render/`、`editor.rs`）**：
   - `RenderState` 仅对当前视口可见块执行懒排版，并与 `vim::vim::VimModel` 联动支持模态编辑。

> **独立宿主接入提示**：在 debug 构建中首次调用编辑器或 Markdown 解析前，需先调用一次 `warp_features::mark_initialized()`（可按需开启 `warp_features::RELEASE_FLAGS`）。

## 主要模块

| 模块 | 职责说明 |
| --- | --- |
| `content/` | `Buffer`、`Anchor`、`SearchConfig`/`Query`、`TextDiff`、`BlockOutline`、`BufferSelectionModel`、撤销栈与 Markdown/HTML 序列化 |
| `model.rs` | `CoreEditorModel` trait 与 `BufferUpdateWrapper` |
| `selection.rs` | 字符/词/行/块选区移动与多光标管理 |
| `search.rs` | 订阅 `BufferEvent` 自动重算命中的有状态 `Searcher` |
| `render/` | `RenderState`、`RichTextStyles`、`Viewport`、`OffsetMap` 与各类块级 GPU 渲染元素 |
| `decoration.rs` | 语法高亮、搜索命中底色与自定义装饰层 |
| `editor.rs` & `multiline.rs` | 高层编辑器视图装配与换行符规范化字符串 |

## 构建与测试

```bash
cargo build -p warp_editor
cargo test -p warp_editor
cargo bench -p warp_editor --no-run
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`asset_cache`](../../shared/asset_cache/README.zh.md)（`shared/asset_cache`，AGPL-3.0-only）
- [`ipynb_parser`](../../shared/ipynb_parser/README.zh.md)（`shared/ipynb_parser`，AGPL-3.0-only）
- [`markdown_parser`](../../shared/markdown_parser/README.zh.md)（`shared/markdown_parser`，AGPL-3.0-only）
- [`string-offset`](../../shared/string-offset/README.zh.md)（`shared/string-offset`，AGPL-3.0-only）
- [`sum_tree`](../../shared/sum_tree/README.zh.md)（`shared/sum_tree`，AGPL-3.0-only）
- [`vim`](../vim/README.zh.md)（`WarpEditor/vim`，AGPL-3.0-only）
- [`warp_core`](../../shared/warp_core/README.zh.md)（`shared/warp_core`，AGPL-3.0-only）
- [`warp_errors`](../../shared/warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）
- [`warp_features`](../../shared/warp_features/README.zh.md)（`shared/warp_features`，AGPL-3.0-only）
- [`warp_util`](../../shared/warp_util/README.zh.md)（`shared/warp_util`，AGPL-3.0-only）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

- [`warp_editor_examples`](../examples/README.zh.md)（`WarpEditor/examples`）

### 主要第三方依赖

`anyhow`、`arrayvec`、`async-channel`、`bytes`、`enum-iterator`、`float-cmp`、`futures-lite`、`html5ever`、`imara-diff`、`instant`、`itertools`、`lazy_static` 等共 34 个外部依赖

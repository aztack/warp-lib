# `warp_editor_examples`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**无头运行的 WarpEditor + Vim 综合引擎实验台（editor_engine_lab），覆盖 Markdown 解析导出、多光标正则批改、Histogram Diff、撤销重做、Vim 状态机事件流与 5 万行 Rope 压测。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_editor_examples`（`v0.1.0`，Rust 2024） |
| 目录路径 | `WarpEditor/examples` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `editor_engine_lab` (bin) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`warp_editor_examples` 编译产出 `editor_engine_lab`，在 `AppBuilder::new_windowless` 无头运行时中完整实现了 `CoreEditorModel`（`DocumentEditor`），用来系统验证 `warp_editor` 与 `vim` 的核心链路。

## 子命令与 4 阶段演示

- **`demo`**（默认）依次执行并断言 4 个完整阶段：
  1. **富文本 Markdown 模型与大纲**：经 `markdown_parser::parse_markdown` -> `Buffer::from_formatted_text` 构建缓冲区，输出 `outline_blocks()`、扫描 `link_url_at_offset` 超链接，并导出往返 Markdown 与 HTML。
  2. **正则检索、多光标批量替换、Histogram Diff 与 Undo/Redo**：在 `SumTree` 上运行 lazy-DFA 正则匹配，通过 `InsertAtCharOffsetRanges` 一次替换多处并添加 3 个并发光标；随后计算 `text_diff` 增量补丁并应用，最后严格断言 `undo(2)` -> `redo(2)` 全程字节级还原。
  3. **Vim 状态机事件流与结构化导航**：向 `VimModel` 注入 `Esc`、`3j`、`2w`、`ci"`、`di(`、`dd`、`vaw`、`u`、`Ctrl-r`，通过 WarpUI 实体订阅总线收集并打印全部真实 `VimEvent`，同时在 Rust 代码块上演示括号配对、`w`/`W` 词迭代与段落跳转。
  4. **50,000 行 SumTree Rope 压测**：构造 3.00 MB 文档，实测 Rope 构建、文件中部 O(log n) 插入以及免拼接全量 lazy-DFA 正则搜索耗时。
- **`outline <file.md>`**：分析任意本地 Markdown 文件的块大纲与链接。
- **`search <pattern> <file> [--regex] [-i]`**：将任意本地文件加载入 `SumTree` 并执行 lazy-DFA 检索。

## 运行方式

```bash
cargo run -p warp_editor_examples -- demo
cargo run -p warp_editor_examples -- outline README.md
cargo run -p warp_editor_examples -- search "Warp[A-Z][a-z]+" README.md --regex
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`markdown_parser`](../../shared/markdown_parser/README.zh.md)（`shared/markdown_parser`，AGPL-3.0-only）
- [`string-offset`](../../shared/string-offset/README.zh.md)（`shared/string-offset`，AGPL-3.0-only）
- [`vim`](../vim/README.zh.md)（`WarpEditor/vim`，AGPL-3.0-only）
- [`warp_editor`](../editor/README.zh.md)（`WarpEditor/editor`，AGPL-3.0-only）
- [`warp_features`](../../shared/warp_features/README.zh.md)（`shared/warp_features`，AGPL-3.0-only）
- [`warpui`](../../WarpUI/warpui/README.zh.md)（`WarpUI/warpui`，MIT）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

叶子包（顶层可执行示例或独立入口）。

### 主要第三方依赖

`anyhow`、`clap`、`env_logger`、`futures-lite`、`pathfinder_color`、`vec1`

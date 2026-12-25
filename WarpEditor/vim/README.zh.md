# `vim`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**与具体编辑器渲染解耦的 Vim 模态编辑有限状态机（VimFSA / VimModel）、寄存器、文本对象与通用 TextBuffer 结构化导航算法。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `vim`（`v0.1.0`，Rust 2024） |
| 目录路径 | `WarpEditor/vim` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `vim` (lib) |
| Cargo Features | 无 |
| 源码规模 | 13 个 Rust 源文件 |

## 概述

`vim`（位于 `WarpEditor/vim`）实现了不绑定特定 UI 渲染层的 Vim 按键序列状态机与文本导航算法。核心 `VimFSA` 逐字符消费输入与 `Keystroke`，维护数字前缀、待定操作符、寄存器与点号重复（dot-repeat）状态，并在命令完整时产出强类型 `VimEvent`。

## 核心能力

- **Vim 有限状态机（`vim::VimFSA` 与 `vim::VimModel`）**：
  - 支持 **Normal**、**Insert**（默认插入态，与 Shell vi-mode 一致）、**Visual**（字符/行选择）与 **Replace** 模式。
  - 完整解析复合命令序列，例如 `3j`、`2w`、`ci"`、`di(`、`dd`、`vaw`、行内查找 `f/F/t/T/;`、命名寄存器（`"a`）、撤销重做与 `.` 重复。
  - `VimModel` 将状态机封装为 `warpui_core::Entity<Event = VimEvent>`，视图或无头引擎可直接订阅事件流。
- **面向任意 `TextBuffer` 的结构化导航函数**：
  - `vim_find_matching_bracket`：双向嵌套括号 `()` / `[]` / `{}` 配对定位。
  - `vim_word_iterator_from_offset`：精确区分 Vim `w`（`WordType::Default`）与 `W`（`WordType::BigWord`）的词首/词尾双向迭代。
  - `find_next_paragraph_end` / `find_previous_paragraph_start`：段落跳转边界计算。
  - `vim_find_char_on_line` 与 `text_objects/`：行内字符查找与 inner/around 词、引号、括号块、行、段落范围计算。
- **寄存器系统（`register.rs`）**：支持默认寄存器 `"`、命名寄存器与黑洞寄存器 `_`。

## 使用示例

```rust
use vim::vim::{BracketChar, Direction, WordBound, WordType};
use vim::{vim_find_matching_bracket, vim_word_iterator_from_offset};
use string_offset::CharOffset;

let match_off = vim_find_matching_bracket(
    buffer,
    &BracketChar::try_from('{').unwrap(),
    CharOffset::from(43),
);
let next_words: Vec<CharOffset> = vim_word_iterator_from_offset(
    CharOffset::from(1),
    buffer,
    Direction::Forward,
    WordBound::Start,
    WordType::BigWord,
)?.take(5).collect();
```

## 构建与测试

```bash
cargo build -p vim
cargo test -p vim
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`string-offset`](../../shared/string-offset/README.zh.md)（`shared/string-offset`，AGPL-3.0-only）
- [`warp_core`](../../shared/warp_core/README.zh.md)（`shared/warp_core`，AGPL-3.0-only）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

- [`warp_editor`](../editor/README.zh.md)（`WarpEditor/editor`）
- [`warp_editor_examples`](../examples/README.zh.md)（`WarpEditor/examples`）

### 主要第三方依赖

`anyhow`、`itertools`、`log`、`unindent`

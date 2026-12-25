# `warp_completer`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**内置 400+ 主流命令规格的语义化 CLI 自动补全引擎，支持 Shell 语法解析、别名展开、模糊排序、文件系统路径补全与动态生成器。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_completer`（`v0.1.0`，Rust 2024） |
| 目录路径 | `WarpTerminal/warp_completer` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_completer` (lib) |
| Cargo Features | `test-util` |
| 源码规模 | 43 个 Rust 源文件 |

## 概述

`warp_completer` 是 Warp 独立的语义命令行补全引擎。只需提供当前输入行、光标位置和宿主实现的 `CompletionContext`，它就会解析 Shell 语法（管道、引号、环境变量前缀、别名），从内置的 **400+ 命令规格注册表**（`warp-command-signatures`）匹配对应子命令/参数/选项，并返回带精确替换区间（`replacement_span`）和文档说明的排序候选项（`SuggestionResults`）。

## 核心能力

- **Shell 语法感知词法与命令解析（`parsers/`）**：正确识别管道、`&&`/`||` 链式命令、前置环境变量赋值、引号与转义符，兼容 POSIX 与 PowerShell（`ShellFamily`）。
- **内置命令规格注册表（`signatures/`）**：`CommandRegistry::global_instance()` 内置 `git`、`docker`、`cargo`、`kubectl`、`npm` 等数百款常用 CLI 的子命令树、参数类型与帮助文档。
- **别名与缩写透明展开（`completer/suggest/alias.rs`）**：例如配置 `gs -> git status` 后，输入 `gs --` 会直接补全 `git status` 的所有选项。
- **可插拔宿主上下文（`completer/context/mod.rs`）**：
  - `CompletionContext`：注入顶层命令、别名、Shell 函数、内置命令、环境变量名与命令注册表。
  - `PathCompletionContext`：提供异步目录列举、当前工作目录 `pwd`、`HOME` 与路径分隔符以驱动本地/远程路径补全。
  - `GeneratorContext`（可选）：执行动态补全脚本（如实时获取 git 分支或容器 ID）。
- **Token 语义描述（`completer::describe`）**：为整条命令行中的每个 token 生成类型与说明，供提示浮层与语法高亮使用。

## 使用示例

```rust
use warp_completer::completer::{CompleterOptions, suggestions};

async fn complete_line<C: warp_completer::completer::CompletionContext>(
    line: &str,
    ctx: &C,
) {
    if let Some(res) = suggestions(line, line.len(), None, CompleterOptions::default(), ctx).await {
        for item in res.suggestions.iter().take(5) {
            println!("{} — {:?}", item.suggestion.display, item.suggestion.description);
        }
    }
}
```

## 构建与测试

```bash
cargo build -p warp_completer
cargo test -p warp_completer
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`command`](../../shared/command/README.zh.md)（`shared/command`，AGPL-3.0-only）
- [`fuzzy_match`](../../shared/fuzzy_match/README.zh.md)（`shared/fuzzy_match`，AGPL-3.0-only）
- [`string-offset`](../../shared/string-offset/README.zh.md)（`shared/string-offset`，AGPL-3.0-only）
- [`warp_cli`](../../shared/warp_cli/README.zh.md)（`shared/warp_cli`，AGPL-3.0-only）
- [`warp_core`](../../shared/warp_core/README.zh.md)（`shared/warp_core`，AGPL-3.0-only）
- [`warp_features`](../../shared/warp_features/README.zh.md)（`shared/warp_features`，AGPL-3.0-only）
- [`warp_util`](../../shared/warp_util/README.zh.md)（`shared/warp_util`，AGPL-3.0-only）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

- [`warp_terminal`](../warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warp_terminal_examples`](../examples/README.zh.md)（`WarpTerminal/examples`）

### 主要第三方依赖

`anyhow`、`async-recursion`、`async-trait`、`clap`、`dirs`、`futures`、`getset`、`instant`、`itertools`、`lazy_static`、`log`、`memo-map` 等共 18 个外部依赖

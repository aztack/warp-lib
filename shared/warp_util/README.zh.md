# `warp_util`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**跨包复用的底层工具库：跨平台与远程路径规范化、Shell 转义、Git/Worktree 工具、内容版本号与异步取消守卫。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_util`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/warp_util` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_util` (lib) |
| Cargo Features | 无 |
| 源码规模 | 19 个 Rust 源文件 |

## 概述

`warp_util` 集中沉淀了被 `warpui_core`、`warp_core`、`warp_editor`、`warp_terminal` 与 `warp_completer` 共同依赖的通用辅助能力。

## 主要模块

| 模块 | 职责说明 |
| --- | --- |
| `path.rs` & `standardized_path.rs` | `ShellFamily`（`Posix`/`PowerShell`）、`EscapeChar`、波浪号展开与跨平台路径规范化 |
| `local_or_remote_path.rs` & `remote_path.rs` | 本地路径与 SSH/容器远程路径统一抽象 |
| `file.rs` & `file_type.rs` | 文本/二进制嗅探（`content_inspector`）与可执行文件检测 |
| `git.rs` & `worktree_names.rs` | Git 仓库与 worktree 轻量辅助 |
| `content_version.rs` & `hashed.rs` | 内容版本号与预哈希包装 |
| `on_cancel.rs` & `sync.rs` & `lazy.rs` | RAII 取消清理守卫与并发辅助 |

## 构建与测试

```bash
cargo test -p warp_util
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`command`](../command/README.zh.md)（`shared/command`，AGPL-3.0-only）
- [`warp_errors`](../warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_cli`](../warp_cli/README.zh.md)（`shared/warp_cli`）
- [`warp_completer`](../../WarpTerminal/warp_completer/README.zh.md)（`WarpTerminal/warp_completer`）
- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`）
- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warp_terminal_examples`](../../WarpTerminal/examples/README.zh.md)（`WarpTerminal/examples`）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`）

### 主要第三方依赖

`anyhow`、`content_inspector`、`directories`、`dirs`、`dunce`、`event-listener`、`futures-util`、`gloo`、`hex`、`is_executable`、`itertools`、`lazy_static` 等共 24 个外部依赖

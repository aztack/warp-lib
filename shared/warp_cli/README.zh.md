# `warp_cli`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**基于 clap 的统一命令行参数定义、后台 Worker 子命令路由、Shell 补全脚本生成与 jaq/jq 风格 JSON 过滤器。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_cli`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/warp_cli` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_cli` (lib) |
| Cargo Features | `integration_tests` |
| 源码规模 | 32 个 Rust 源文件 |

## 概述

`warp_cli` 承载了全套 `clap` 命令行语法定义，包括桌面启动参数（`AppArgs`）、内部后台 Worker 子命令（如 `terminal-server` 与 `TerminalServerArgs`）、本地控制命令、MCP/Agent/Model 子命令、Shell 补全脚本生成（`clap_complete`）以及内置 `jq` 表达式过滤（`jaq-all`）。

`warp_terminal` 与 `warp_completer` 依赖该包共享 Worker 启动参数与 CLI 自身补全定义。

## 核心导出

- **`Args` / `AppArgs` / `WorkerCommand` / `TerminalServerArgs`**：主程序与 Worker 进程统一参数解析。
- **`completions.rs`**：生成 zsh / bash / fish / PowerShell 补全脚本。
- **`json_filter.rs`**：基于 `jaq-all` 的结构化输出过滤。

## 构建与测试

```bash
cargo test -p warp_cli
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`local_control`](../local_control/README.zh.md)（`shared/local_control`，AGPL-3.0-only）
- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`，AGPL-3.0-only）
- [`warp_features`](../warp_features/README.zh.md)（`shared/warp_features`，AGPL-3.0-only）
- [`warp_util`](../warp_util/README.zh.md)（`shared/warp_util`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_completer`](../../WarpTerminal/warp_completer/README.zh.md)（`WarpTerminal/warp_completer`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）

### 主要第三方依赖

`anyhow`、`cfg-if`、`cfg_aliases`、`chrono`、`clap`、`clap_complete`、`color-print`、`humantime`、`jaq-all`、`serde`、`serde_json`、`url` 等共 14 个外部依赖

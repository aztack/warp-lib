# `warp_terminal_examples`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**可实际运行的 Block 化终端综合示例（block_terminal_runner），串联 VT100 仿真重排/拆分、真实 Unix PTY 执行与实时密钥脱敏，以及语义 CLI 自动补全。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_terminal_examples`（`v0.1.0`，Rust 2024） |
| 目录路径 | `WarpTerminal/examples` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `block_terminal_runner` (bin) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`warp_terminal_examples` 编译产出可执行工具 `block_terminal_runner`，完整演示如何在独立程序中组合使用 `warp_terminal`、`secret_redaction` 与 `warp_completer`。

## 子命令与 3 阶段演示

- **`demo`**（默认）串行验证 3 个完整阶段：
  1. **VT100 / TrueColor / 进度条覆写 / OSC-8 / 中文宽字符仿真**：通过 `ansi::Processor::parse_bytes` 将复杂转义流注入 `BlockGrid`，验证同行进度条覆写（`[2K`）、网格级 `RegexDFAs` 正则搜索（`grid.find`）、`100 -> 48` 列折行重排（`grid.resize`）以及按行无损拆分（`grid.split`）。
  2. **真实 Unix PTY 执行 + 实时敏感信息脱敏**：调用 `nix::pty::openpty` 启动真实伪终端子进程，输出含模拟 AWS Key / API Key / Bearer / 企业内部令牌的流式文本，由开启 `ObfuscateSecrets::Yes` 的 `BlockGrid` 实时打码，并输出脱敏视图与原文视图对比以及企业级/用户级分级识别结果。
  3. **语义 CLI 自动补全**：基于真实目录读取、别名（`gs -> git status`）与环境变量实现 `LocalCompletionContext`，接入 `CommandRegistry::global_instance()` 实测 `git che`、`docker run --`、`cargo bu`、别名展开 `gs --` 与本地路径 `cat ./` 补全。
- **`exec "<命令>" [--cols 100] [--rows 30] [--redact]`**：在真实 Unix PTY 中执行任意 Shell 命令并捕获到 `BlockGrid`（支持自动脱敏）。
- **`complete "<部分命令行>"`**：对任意输入前缀查询语义补全候选项。

## 运行方式

```bash
cargo run -p warp_terminal_examples -- demo
cargo run -p warp_terminal_examples -- exec "printf '\033[32mHello from PTY\033[0m\n' && uname -a"
cargo run -p warp_terminal_examples -- complete "docker run --"
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`regex_dfas`](../../shared/regex_dfas/README.zh.md)（`shared/regex_dfas`，AGPL-3.0-only）
- [`secret_redaction`](../secret_redaction/README.zh.md)（`WarpTerminal/secret_redaction`，AGPL-3.0-only）
- [`warp_completer`](../warp_completer/README.zh.md)（`WarpTerminal/warp_completer`，AGPL-3.0-only）
- [`warp_features`](../../shared/warp_features/README.zh.md)（`shared/warp_features`，AGPL-3.0-only）
- [`warp_terminal`](../warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`，AGPL-3.0-only）
- [`warp_util`](../../shared/warp_util/README.zh.md)（`shared/warp_util`，AGPL-3.0-only）

### 被以下包依赖

叶子包（顶层可执行示例或独立入口）。

### 主要第三方依赖

`anyhow`、`async-broadcast`、`async-channel`、`async-trait`、`clap`、`env_logger`、`nix`、`regex`、`smol_str`、`tokio`、`typed-path`

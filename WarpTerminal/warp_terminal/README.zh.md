# `warp_terminal`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**面向 Block（命令块）的 VT100/ANSI/TrueColor/OSC-8 终端仿真引擎、跨平台 PTY 运行时、网格级正则搜索与实时敏感信息打码。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_terminal`（`v0.0.0`，Rust 2024） |
| 目录路径 | `WarpTerminal/warp_terminal` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_terminal` (lib) |
| Cargo Features | `crash_reporting`、`integration_tests`、`local_fs`、`local_tty`、`remote_tty`、`test-util`、`tui` |
| 源码规模 | 90 个 Rust 源文件 |

## 概述

`warp_terminal` 是 Warp 的核心终端仿真与 PTY 执行库。它突破传统终端“一整张无限滚动字符画布”的模型，将每条命令的输出封装为独立的 **`BlockGrid`**，各自拥有独立的字符网格、超链接注册表、光标状态、敏感信息脱敏状态，并支持动态折行重排与按行拆分。

## 核心架构与运行机制

1. **ANSI / VT100 解析状态机（`model/ansi/`）**：
   - 基于 Warp 定制的 `vte` 状态机（`ansi::Processor::parse_bytes`）。
   - 完整支持 24-bit TrueColor 与 256 色 SGR、光标定位、进度条同行覆写（`[2K`）、备用屏幕、括号粘贴、中日韩/Emoji 宽字符以及 OSC-8 可点击超链接（`HyperlinkRegistry`）。
2. **Block 化网格存储（`model/blockgrid.rs`、`model/grid/`）**：
   - `BlockGrid` 内部封装 `GridHandler` 与紧凑型 `GridStorage` / `FlatStorage`（通过属性区间映射降低大日志内存占用）。
   - 支持窗口宽度变化时 `resize(SizeInfo)` 自动折行重排、`split(NonZeroUsize)` 无损拆分成两个独立块，以及直接基于 `RegexDFAs` 在单元格网格上流式正则搜索（`find(&dfas)`）。
3. **内置实时敏感信息脱敏（`model/secrets.rs`、`model/grid/secrets.rs`）**：
   - 开启 `ObfuscateSecrets::Yes` 后联动 `secret_redaction` 自动扫描并标记网格中的密钥，提供安全导出视图（`contents_to_string_force_secrets_obfuscated`）与特权原文视图（`contents_to_string_with_secrets_unobfuscated`）。
4. **跨平台 PTY 运行时与 Shell 集成（`local_tty/`、`shell/`、`bootstrap.rs`）**：
   - 覆盖 Unix PTY（`mio` 事件循环、信号转发与可分离 terminal server 协议）、Windows ConPTY 及 Docker Sandbox 启动器。

> **独立宿主接入提示**：在 debug 构建下创建 `BlockGrid` 前，请先调用一次 `warp_features::mark_initialized()`。

## 主要模块

| 模块 | 职责说明 |
| --- | --- |
| `model/blockgrid.rs` | `BlockGrid` —— 单块终端输出状态、重排、拆分、搜索与脱敏导出 |
| `model/ansi/` | `Processor`、CSI/OSC/DCS 控制序列处理与终端模式位 |
| `model/grid/` | `GridHandler`、`GridStorage`/`FlatStorage`、宽字符/选区游标、折行与超链接表 |
| `local_tty/` | Unix/Windows PTY 创建、异步 IO 循环、terminal server IPC 协议与会话录制 |
| `shell/` & `bootstrap.rs` | Shell 识别、启动注入与 OSC 钩子解析 |
| `event.rs` & `event_listener.rs` | `ChannelEventListener` —— 将后台 PTY 线程事件桥接到 UI/业务层 |
| `runtime.rs` & `writeable_pty.rs` | `SizeInfo` 与 PTY 写入抽象 |

## Cargo Features

`local_tty`、`remote_tty`、`local_fs`、`tui`、`crash_reporting`、`integration_tests`、`test-util`。

## 构建与测试

```bash
cargo build -p warp_terminal
cargo test -p warp_terminal
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`channel_versions`](../../shared/channel_versions/README.zh.md)（`shared/channel_versions`，AGPL-3.0-only）
- [`command`](../../shared/command/README.zh.md)（`shared/command`，AGPL-3.0-only）
- [`regex_dfas`](../../shared/regex_dfas/README.zh.md)（`shared/regex_dfas`，AGPL-3.0-only）
- [`secret_redaction`](../secret_redaction/README.zh.md)（`WarpTerminal/secret_redaction`，AGPL-3.0-only）
- [`string-offset`](../../shared/string-offset/README.zh.md)（`shared/string-offset`，AGPL-3.0-only）
- [`warp_assets`](../../shared/warp_assets/README.zh.md)（`shared/warp_assets`，AGPL-3.0-only）
- [`warp_cli`](../../shared/warp_cli/README.zh.md)（`shared/warp_cli`，AGPL-3.0-only）
- [`warp_completer`](../warp_completer/README.zh.md)（`WarpTerminal/warp_completer`，AGPL-3.0-only）
- [`warp_core`](../../shared/warp_core/README.zh.md)（`shared/warp_core`，AGPL-3.0-only）
- [`warp_errors`](../../shared/warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）
- [`warp_features`](../../shared/warp_features/README.zh.md)（`shared/warp_features`，AGPL-3.0-only）
- [`warp_isolation_platform`](../../shared/isolation_platform/README.zh.md)（`shared/isolation_platform`，AGPL-3.0-only）
- [`warp_util`](../../shared/warp_util/README.zh.md)（`shared/warp_util`，AGPL-3.0-only）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

- [`warp_terminal_examples`](../examples/README.zh.md)（`WarpTerminal/examples`）

### 主要第三方依赖

`anyhow`、`async-broadcast`、`async-channel`、`async-io`、`base64`、`bimap`、`bincode`、`bitflags`、`bitflags-serde-legacy`、`bounded-vec-deque`、`byte-unit`、`bytemuck` 等共 62 个外部依赖

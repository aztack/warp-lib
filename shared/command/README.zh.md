# `command`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**跨平台同步/异步子进程启动封装，解决 Windows 后台命令控制台闪烁问题，并处理 Unix/Win32 Job Object/WSL 进程管理。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `command`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/command` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `command` (lib) |
| Cargo Features | `test-util` |
| 源码规模 | 6 个 Rust 源文件 |

## 概述

`command` 对 `std::process::Command` 与 `async_process::Command` 做了统一安全封装，重点消除 Windows 下后台调用子进程时瞬闪黑框的问题（自动附加 `CREATE_NO_WINDOW` 标志），并集成 Win32 Job Object 生命周期回收与 WSL 调用辅助。

## 主要模块

- **`blocking`**：同步子进程构建器。
- **`r#async`**：基于 `async-process` 的异步子进程构建器。
- **`unix` / `windows` / `wsl`**：各平台进程组与 WSL 适配辅助。

## 构建与测试

```bash
cargo test -p command
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`warp_errors`](../warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）

### 被以下包依赖

- [`local_control`](../local_control/README.zh.md)（`shared/local_control`）
- [`warp_completer`](../../WarpTerminal/warp_completer/README.zh.md)（`WarpTerminal/warp_completer`）
- [`warp_isolation_platform`](../isolation_platform/README.zh.md)（`shared/isolation_platform`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warp_util`](../warp_util/README.zh.md)（`shared/warp_util`）
- [`warpui`](../../WarpUI/warpui/README.zh.md)（`WarpUI/warpui`）

### 主要第三方依赖

`anyhow`、`async-process`、`futures-lite`、`lazy_static`、`libc`、`log`、`thiserror`、`win32job`、`windows`

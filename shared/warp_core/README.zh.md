# `warp_core`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**工作区核心共享基础层：应用路径、执行模式、隐私安全日志宏、主题原语、会话标识、防抖定时器与命令元数据。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_core`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/warp_core` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_core` (lib) |
| Cargo Features | `integration_tests`、`local_fs`、`release_bundle`、`standalone`、`test-util` |
| 源码规模 | 37 个 Rust 源文件 |

## 概述

`warp_core` 是 `warp_editor`、`vim`、`warp_terminal`、`warp_completer`、`secret_redaction` 与 `warp_cli` 共同依赖的中心基础库，将跨模块基础领域模型与平台路径/日志约定统一沉淀，避免各核心库互相耦合或依赖主程序。

## 主要模块

| 模块 | 职责说明 |
| --- | --- |
| `app_id.rs` & `session_id.rs` | 强类型 `AppId` 与 `SessionId` 标识 |
| `channel/` | 发布渠道配置与运行态 |
| `execution_mode.rs` | 纯本地与云端运行模式切换状态 |
| `paths.rs` & `operating_system_info.rs` | 跨平台配置/缓存/数据目录与操作系统信息 |
| `safe_log/` & `telemetry/` | 脱敏日志宏（`safe_info!` / `safe_warn!` / `safe_error!`）与埋点桥接 |
| `ui/` | GUI 与编辑器共享的主题、颜色与填充定义 |
| `r#async/` & `interval_timer.rs` & `sync_queue.rs` | 防抖器、周期定时器与队列原语 |
| `command.rs` & `semantic_selection.rs` | `ExitCode` 与语义选中分词规则 |

## 构建与测试

```bash
cargo test -p warp_core
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`settings`](../settings/README.zh.md)（`shared/settings`，AGPL-3.0-only）
- [`settings_value`](../settings_value/README.zh.md)（`shared/settings_value`，AGPL-3.0-only）
- [`string-offset`](../string-offset/README.zh.md)（`shared/string-offset`，AGPL-3.0-only）
- [`warp_errors`](../warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）
- [`warp_features`](../warp_features/README.zh.md)（`shared/warp_features`，AGPL-3.0-only）
- [`warp_util`](../warp_util/README.zh.md)（`shared/warp_util`，AGPL-3.0-only）
- [`warpui_core`](../../WarpUI/warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）
- [`warpui_extras`](../warpui_extras/README.zh.md)（`shared/warpui_extras`，AGPL-3.0-only）
- [`websocket`](../websocket/README.zh.md)（`shared/websocket`，AGPL-3.0-only）

### 被以下包依赖

- [`secret_redaction`](../../WarpTerminal/secret_redaction/README.zh.md)（`WarpTerminal/secret_redaction`）
- [`vim`](../../WarpEditor/vim/README.zh.md)（`WarpEditor/vim`）
- [`warp_cli`](../warp_cli/README.zh.md)（`shared/warp_cli`）
- [`warp_completer`](../../WarpTerminal/warp_completer/README.zh.md)（`WarpTerminal/warp_completer`）
- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）
- [`warp_isolation_platform`](../isolation_platform/README.zh.md)（`shared/isolation_platform`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）

### 主要第三方依赖

`anyhow`、`async-broadcast`、`cfg-if`、`chrono`、`command-corrections`、`concat-idents`、`dashmap`、`directories`、`dirs`、`enum-iterator`、`futures`、`futures-lite` 等共 38 个外部依赖

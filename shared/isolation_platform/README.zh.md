# `warp_isolation_platform`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**容器与沙箱隔离环境探测（Docker / Docker Sandbox / Kubernetes / Namespace）及工作负载身份令牌签发库。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_isolation_platform`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/isolation_platform` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `warp_isolation_platform` (lib) |
| Cargo Features | 无 |
| 源码规模 | 5 个 Rust 源文件 |

## 概述

`warp_isolation_platform`（位于 `shared/isolation_platform`）用于在运行时识别进程是否处于 Docker、Docker Sandbox、Kubernetes Pod 或 Namespace 等隔离环境中，并在平台支持时获取短期工作负载令牌（`WorkloadToken`）。主要供 `warp_terminal` 在 Linux/容器场景下集成。

## 核心导出

- **`IsolationPlatformType`**：区分 `Docker`、`DockerSandbox`、`Kubernetes`、`Namespace`（支持 `WARP_ISOLATION_PLATFORM` 环境变量指定）。
- **`detect()`**：带 `OnceLock` 缓存的运行环境探测。
- **`workload_token_available()` / `issue_workload_token()`**：查询与获取带过期时间的工作负载凭据。

## 构建与测试

```bash
cargo test -p warp_isolation_platform
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`command`](../command/README.zh.md)（`shared/command`，AGPL-3.0-only）
- [`warp_core`](../warp_core/README.zh.md)（`shared/warp_core`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）

### 主要第三方依赖

`anyhow`、`base64`、`chrono`、`log`、`serde`、`serde_json`、`thiserror`

# `computer_use_mcp`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**基于 MCP（Model Context Protocol）的标准 stdio 服务端，将 computer_use 桥接给外部 AI Agent，并内置视觉坐标缩放与键位方言转换。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `computer_use_mcp`（`v0.0.0`，Rust 2024） |
| 目录路径 | `WarpComputerUse/computer_use_mcp` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `computer_use_mcp` (lib) |
| Cargo Features | 无 |
| 源码规模 | 10 个 Rust 源文件 |

## 概述

`computer_use_mcp` 基于 `rmcp` 将 `computer_use` 封装为标准的 **MCP stdio 服务端**。外部大模型或 Agent 框架无需关心 Retina 物理像素换算或各操作系统的键码差异，只需调用标准 MCP 工具即可完成“看屏幕 -> 计算坐标 -> 执行操作 -> 回收截图”的闭环。

与 `computer_use` 一样，该包对 `shared/` **零依赖**，可独立集成到任意 MCP 宿主或独立命令行工具中。

## 核心机制与安全保障

1. **高精度视觉坐标缩放（`coords.rs`）**：
   - 视觉模型对输入图像分辨率有上限与最佳区间（Anthropic `1568px` 长边 / `1.15M` 像素约束，OpenAI `1600px` / `10.24M` 约束，由 `ImageConstraints` 表达）。
   - 每次截屏都会按确定性比例缩放，并在会话中缓存原屏与模型图尺寸；收到模型返回的 `(x, y)` 后先做越界校验再逆映射到原生屏幕像素；支持局部放大（`zoom`）同时保持全局坐标系不漂移。
2. **多模型键位方言翻译（`keys.rs`）**：
   - 通过 `KeyDialect` 兼容 Anthropic 与 OpenAI/DOM 风格的键名（如 `Return`、`Delete`、`BackSpace` 及 `cmd+shift+p` 组合键），统一转换为当前平台的 `computer_use::Key`。
3. **有状态会话兜底释放（`session.rs`）**：
   - 持续跟踪按下未释放的鼠标按键与修饰键；动作报错或会话结束时自动释放所有按键，避免把宿主机桌面卡死在“一直按住 Shift/左键”的状态。
   - 限制单次等待时长与连击次数，并在输入后等待 `settle_delay` 让 UI 渲染稳定再截图返回。
4. **录屏与产物上报（`recording.rs`、`publish.rs`）**：
   - 在 `ComputerUseMcpConfig` 中配置 `RecordingDestination` 后，自动向模型暴露录屏开始/停止/旁白等工具。

## 模块说明

| 模块 | 核心导出与职责 |
| --- | --- |
| `stdio.rs` | `run_stdio(ComputerUseMcpConfig)` —— 启动独立单线程 Tokio 运行时，在 stdin/stdout 上提供 MCP JSON-RPC 服务 |
| `server.rs` | `ComputerUseMcpServer` —— `rmcp` 工具注册、`schemars` 参数 Schema 生成与分发 |
| `session.rs` | 会话状态管理、屏幕几何缓存、异常自动松键保护 |
| `actions.rs` | 完整动作执行管线（点击/拖拽/滚轮/输入/快捷键/放大/等待 + settle + 截图） |
| `coords.rs` | `ImageConstraints` 与双向坐标换算 |
| `keys.rs` | `KeyDialect` 与组合键解析 |
| `recording.rs` & `publish.rs` | 录屏输出目录、旁白同步与截图产物上报 |

## 使用示例

```rust
use std::time::Duration;
use computer_use_mcp::{ComputerUseMcpConfig, ImageConstraints, KeyDialect, run_stdio};

fn main() -> anyhow::Result<()> {
    let config = ComputerUseMcpConfig {
        image_constraints: ImageConstraints::anthropic(),
        key_dialect: KeyDialect::Anthropic,
        settle_delay: Duration::from_millis(250),
        recording: None,
        recording_end_card: false,
        narration_enabled: false,
        screenshots: None,
    };
    // 注意：run_stdio 内部会自建 Tokio 运行时，请从同步 main 直接调用
    run_stdio(config)
}
```

## 构建与测试

```bash
cargo build -p computer_use_mcp
cargo test -p computer_use_mcp
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`computer_use`](../computer_use/README.zh.md)（`WarpComputerUse/computer_use`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_computer_use_examples`](../examples/README.zh.md)（`WarpComputerUse/examples`）

### 主要第三方依赖

`anyhow`、`base64`、`libc`、`log`、`rmcp`、`schemars`、`serde`、`serde_json`、`tempfile`、`tokio`

# `warp_computer_use_examples`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**可直接运行的桌面自动化演示工具（computer_use_studio），覆盖窗口枚举、视觉坐标矩阵、截图往返校验、JSON 工作流执行与 MCP 服务启动。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warp_computer_use_examples`（`v0.1.0`，Rust 2024） |
| 目录路径 | `WarpComputerUse/examples` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `computer_use_studio` (bin) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`warp_computer_use_examples` 编译产出可执行文件 `computer_use_studio`，以贴近真实 Agent 集成场景的方式演示 `computer_use` 与 `computer_use_mcp` 的全部核心能力。

## 子命令说明

| 子命令 | 功能说明 |
| --- | --- |
| `inspect [--json] [--app <过滤词>]` | 检测当前平台能力、按应用分组枚举实时可见窗口，并输出 1080p / 14 寸 Retina / 4K / 5K 显示器在 Anthropic（`1568/1.15M`）与 OpenAI（`1600/10.24M`）预设下的坐标缩放矩阵。 |
| `capture <out.png> [--app ... | --pid ... --window-id ...] [--region x1,y1,x2,y2] [--preset anthropic|openai]` | 执行全屏或后台单窗口截屏保存为 PNG，并现场校验 `模型坐标 <-> 原生像素坐标` 往返映射误差。 |
| `run-script <workflow.json> [--live]` | 解析并校验声明式 JSON `TargetedAction` 动作脚本（默认 dry-run 只校验不注入输入；加 `--live` 才真实执行并在结束时调用 `end_background_session` 清理会话）。目录内附带 `sample_workflow.json`。 |
| `mcp-stdio [--preset anthropic|openai] [--settle-ms 250] [--record-dir <目录>]` | 启动真实 MCP stdio 服务端，可直接接入外部 AI Agent 客户端。 |

## 运行方式

```bash
# 只读探测系统能力、实时窗口列表与坐标缩放矩阵
cargo run -p warp_computer_use_examples -- inspect

# 校验内置 JSON 工作流（默认 dry-run，不会触发真实键鼠输入）
cargo run -p warp_computer_use_examples -- run-script WarpComputerUse/examples/sample_workflow.json

# 截屏并执行坐标往返校验（macOS 需授屏幕录制权限）
cargo run -p warp_computer_use_examples -- capture /tmp/desktop.png --preset anthropic

# 启动真实 MCP stdio 服务
cargo run -p warp_computer_use_examples -- mcp-stdio --preset anthropic
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`computer_use`](../computer_use/README.zh.md)（`WarpComputerUse/computer_use`，AGPL-3.0-only）
- [`computer_use_mcp`](../computer_use_mcp/README.zh.md)（`WarpComputerUse/computer_use_mcp`，AGPL-3.0-only）

### 被以下包依赖

叶子包（顶层可执行示例或独立入口）。

### 主要第三方依赖

`anyhow`、`clap`、`env_logger`、`serde`、`serde_json`、`tokio`

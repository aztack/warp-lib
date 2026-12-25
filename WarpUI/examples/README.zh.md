# `warpui_examples`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**基于 MIT 协议 warpui 构建的多栏原生 Metal GPU 开发者工作台（warpui_workbench），完整演示实体模型、多页签、实时滑块、快捷键与异步流水线。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warpui_examples`（`v0.1.0`，Rust 2024） |
| 目录路径 | `WarpUI/examples` |
| 开源协议 | `MIT` |
| 构建目标 | `warpui_workbench` (bin) |
| Cargo Features | 无 |
| 源码规模 | 3 个 Rust 源文件 |

## 概述

`warpui_examples` 编译产出 `warpui_workbench`，是一个完全基于 MIT 协议 `warpui` 编写的多栏桌面工作台应用，不依赖其他任何 GUI 框架。

## 演示特性

- **Entity-Model-Handle 响应式状态管理（`src/model.rs`）**：`WorkbenchModel` 统一维护任务列表、筛选条件、主题/布局参数、异步作业状态与实时事件日志，通过强类型 `WorkbenchEvent` 驱动视图刷新。
- **三个交互式页签（`src/root_view.rs`）**：
  1. **任务看板（Tasks）**：支持 `All/Open/Done` 筛选、模块标签、持久化 `MouseStateHandle` 悬停/点击，以及完整键盘快捷键（`Cmd+1/2/3` 切页、`Cmd+N` 新建、`j/k` 移动、`Space` 切换完成、`Backspace` 删除）。
  2. **布局与主题实验室（Theme Studio）**：3 个实时 `Slider` 控件动态调节圆角、间距与强调色，支持 `Cmd+T` 切换明暗主题、`Cmd+B` 折叠右侧实时检查器。
  3. **异步作业流水线（Job Runner）**：基于 `ctx.spawn` + `warpui::r#async::Timer` 并发调度 3 阶段后台构建流，并实时把进度写入事件日志。
- **无窗口冒烟模式（`--smoke`）**：通过 `AppBuilder::new_windowless` 在终端中自动跑完状态变更与 3 阶段异步流水线并校验结果。

## 运行方式

```bash
export PATH="$HOME/.cargo/bin:$PATH"
export SDKROOT=/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk

# 启动原生 Metal GPU 桌面窗口
cargo run -p warpui_examples

# 无窗口模式跑通实体事件图与异步流水线冒烟校验
cargo run -p warpui_examples -- --smoke
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`warpui`](../warpui/README.zh.md)（`WarpUI/warpui`，MIT）

### 被以下包依赖

叶子包（顶层可执行示例或独立入口）。

### 主要第三方依赖

`anyhow`、`env_logger`、`pathfinder_color`、`pathfinder_geometry`

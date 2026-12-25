# `computer_use`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**零内部依赖的跨平台桌面截屏、键鼠输入合成、后台窗口控制与带操作轨迹标注的录屏引擎。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `computer_use`（`v0.0.0`，Rust 2024） |
| 目录路径 | `WarpComputerUse/computer_use` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `computer_use` (lib)、`use_computer` (bin) |
| Cargo Features | `test-util` |
| 源码规模 | 45 个 Rust 源文件 |

## 概述

`computer_use` 为 **macOS**、**Windows** 和 **Linux（X11 与 Wayland）** 提供了一套统一的 Rust 桌面自动化与屏幕捕获抽象。在 `warp-lib` 中，它已完全剥离所有 Warp 内部 crate（移除了 `warpui_core`、`command`、`warp_errors`），仅依赖 Tokio、`image` 与各平台系统绑定，可直接嵌入任意 Rust Agent 或自动化工具。

包内还附带一个独立命令行二进制 `use_computer`，便于从终端直接调试截屏与输入动作。

## 核心能力

- **跨平台屏幕与单窗口捕获**：
  - **macOS**：基于 CoreGraphics / ScreenCaptureKit 实现全屏与按窗口截图、HiDPI 缩放因子探测（`screenshot_scale_factor`），并通过事件 Tap 隔离实现后台窗口操作（`mac/activation.rs`），尽量避免抢占前台焦点。
  - **Windows**：基于 Win32 GDI/DXGI 截屏与 `SendInput` 键鼠注入。
  - **Linux**：同时提供 **X11**（`x11rb` + XTest）与 **Wayland**（`ashpd` XDG RemoteDesktop Portal）两套后端。
- **结构化动作模型**：通过 `Actor::execute(&TargetedAction)` 对 `Target::Screen` 或指定 `Target::Window { pid, window_id }` 执行移动、点击、双击/三击、拖拽、滚轮、输入文本、组合键、区域截图与等待。
- **操作感知录屏与后处理**：`create_recorder` 搭配 `RecordingActionLog` 可实时录制操作视频（调用 `ffmpeg`），自动裁剪空闲停顿、绘制平滑光标轨迹/点击波纹/脱敏按键提示条（`overlay.rs`）、支持旁白音轨合成与缩略图生成（`thumbnail.rs`）。
- **窗口枚举与后台会话管理**：提供 `enumerate_windows`、`background_supported` 与 `end_background_session`，便于按归属者（owner）安全回收后台控制状态。

## 模块与核心 API

| 模块 / 文件 | 职责说明 |
| --- | --- |
| `src/lib.rs` | 核心 trait（`Actor`、`Recorder`）、动作/目标类型（`TargetedAction`、`Action`、`Key`、`WindowInfo`）与平台分发入口 |
| `src/mac/` | macOS `CGEvent` 键鼠合成、窗口与区域截屏、后台激活隔离、录屏封装 |
| `src/windows/` | Win32 `SendInput`、虚拟键码映射、窗口枚举与截屏 |
| `src/linux/x11/` & `wayland/` | Linux X11 XTest 与 Wayland Portal 会话后端 |
| `src/overlay.rs` | 录屏叠加层：点击扩散环、拖拽轨迹、光标缓动插值与脱敏键盘胶囊 |
| `src/recording_*.rs` | 操作日志分组、空闲片段裁剪、时长探测、ffmpeg 后处理与旁白混流 |
| `src/bin/use_computer.rs` | 独立 CLI 调试工具 |

## 使用示例

```rust
use computer_use::{
    Action, Target, TargetedAction, create_actor, enumerate_windows,
    is_supported_on_current_platform,
};

async fn probe_desktop() -> anyhow::Result<()> {
    if !is_supported_on_current_platform() {
        return Ok(());
    }
    let windows = enumerate_windows()?;
    println!("当前可见窗口数: {}", windows.len());

    let actor = create_actor()?;
    let result = actor.execute(&TargetedAction {
        target: Target::Screen,
        action: Action::Screenshot { region: None },
        owner: Some("my-agent".into()),
    }).await?;
    println!("截图完成: {result:?}");
    Ok(())
}
```

## 构建与测试

```bash
cargo build -p computer_use
cargo test -p computer_use
cargo run -p computer_use --bin use_computer -- --help
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 该包**零内部工作区依赖**，可完全独立抽离复用。

### 被以下包依赖

- [`computer_use_mcp`](../computer_use_mcp/README.zh.md)（`WarpComputerUse/computer_use_mcp`）
- [`warp_computer_use_examples`](../examples/README.zh.md)（`WarpComputerUse/examples`）

### 主要第三方依赖

`anyhow`、`ashpd`、`async-trait`、`cfg-if`、`cfg_aliases`、`clap`、`dispatch2`、`futures`、`image`、`instant`、`libc`、`log` 等共 28 个外部依赖

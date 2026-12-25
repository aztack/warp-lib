# `warpui`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**MIT 协议的 GPU 加速原生桌面 UI 框架（macOS 原生 Metal，Linux/Windows 基于 wgpu/WGSL，并内置无窗口 Headless 运行模式）。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warpui`（`v0.0.0`，Rust 2024） |
| 目录路径 | `WarpUI/warpui` |
| 开源协议 | `MIT` |
| 构建目标 | `warpui` (lib)、`animated-gradient-text` (example)、`animated_images` (example)、`autotracking` (example)、`blur` (example)、`draggable` (example)、`example-black-background-box` (example)、`flex` (example)、`flex-expand` (example)、`formatted-text` (example)、`frame-capture-test` (example)、`image` (example)、`list` (example)、`manual-scrolling` (example)、`percentage` (example)、`resizable` (example)、`scrolling` (example)、`segmented-control` (example)、`selectable` (example)、`shadows` (example)、`slider` (example)、`table-sample` (example)、`typed_actions` (example)、`headless_main_thread` (test) |
| Cargo Features | `defer_scene_build`、`enable-metal-frame-capture`、`experimental-wgpu-renderer`、`fontkit-rasterizer`、`integration_tests`、`log_named_telemetry_events`、`schema_gen`、`settings_value`、`test-util`、`traces` |
| 源码规模 | 97 个 Rust 源文件 |

## 概述

`warpui` 是 **WarpUI**（**MIT 协议**）的平台集成与 GPU 渲染层。它完整重导出 `warpui_core::*`，并将其接入各操作系统的原生窗口循环、键鼠与输入法、剪贴板、系统字体光栅化以及硬件加速着色器管线。

除 `WarpUI/examples` 中的多栏工作台应用外，本包 `examples/` 目录还自带 **22 个专题小示例**（`flex`、`slider`、`segmented-control`、`table-sample`、`blur`、`shadows`、`draggable`、`typed_actions` 等）。

## 平台与渲染后端

- **macOS（原生 Cocoa + Metal）**：
  - `build.rs` 在编译期调用 Apple `MetalToolchain` 编译 `shaders.metal`（根目录 `.cargo/config.toml` 已自动配置 `MACOSX_DEPLOYMENT_TARGET`）。
  - 直接通过 `objc2` / `objc2-metal` / `objc2-app-kit` 驱动原生窗口、Retina 缩放、CoreText 字形渲染、系统菜单、弹窗与中文 IME 预编辑文本。
- **Linux & Windows（winit + wgpu / WGSL）**：
  - 通过 `wgpu` 与 WGSL 着色器支持 Vulkan / DX12 / OpenGL（在 macOS 上也可通过 `--features experimental-wgpu-renderer` 切换）。
- **无窗口模式（`platform/headless/`）**：
  - `AppBuilder::new_windowless(...)` 可在不创建图形窗口的情况下运行完整 `App` 事件循环、实体对象图与异步定时器，非常适合嵌入无头引擎（如 `WarpEditor/examples`）及自动化冒烟测试。

## 主要模块

| 模块 | 职责说明 |
| --- | --- |
| `platform/mac/` | 原生 Cocoa 窗口、Metal 渲染后端、CoreText 字体、剪贴板、菜单与告警框 |
| `platform/winit/` & `linux/` & `windows/` | 跨平台窗口、Wayland/X11/Win32 适配与 wgpu WGSL 渲染管线 |
| `platform/headless/` | 无头事件循环与 `AppBuilder::new_windowless` |
| `fonts/` | 跨平台字体枚举与字形图集光栅化 |
| `rendering/` | GPU 纹理图集、批量矩形/字形/阴影/高斯模糊管线 |
| `windowing/` & `browser.rs` | 多窗口生命周期、屏幕几何指标与外部浏览器跳转 |

## 使用示例

```rust
use pathfinder_geometry::vector::vec2f;
use warpui::platform::{AppBuilder, AppCallbacks, WindowBounds};
use warpui::AddWindowOptions;

fn launch(assets: Box<dyn warpui::AssetProvider>) {
    let app = AppBuilder::new(AppCallbacks::default(), assets, None);
    let _ = app.run(|ctx| {
        let options = AddWindowOptions {
            window_bounds: WindowBounds::ExactSize(vec2f(960.0, 640.0)),
            ..Default::default()
        };
        ctx.add_window(options, |window_ctx| MyRootView::new(window_ctx));
    });
}
```

## 构建与运行内置小示例（macOS）

```bash
export PATH="$HOME/.cargo/bin:$PATH"
export SDKROOT=/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk

cargo build -p warpui
cargo run -p warpui --example slider
cargo run -p warpui --example segmented-control
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`command`](../../shared/command/README.zh.md)（`shared/command`，AGPL-3.0-only）
- [`markdown_parser`](../../shared/markdown_parser/README.zh.md)（`shared/markdown_parser`，AGPL-3.0-only）
- [`sum_tree`](../../shared/sum_tree/README.zh.md)（`shared/sum_tree`，AGPL-3.0-only）
- [`warp_errors`](../../shared/warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）
- [`warpui_core`](../warpui_core/README.zh.md)（`WarpUI/warpui_core`，MIT）

### 被以下包依赖

- [`warp_editor_examples`](../../WarpEditor/examples/README.zh.md)（`WarpEditor/examples`）
- [`warpui_examples`](../examples/README.zh.md)（`WarpUI/examples`）

### 主要第三方依赖

`anyhow`、`arboard`、`async-io`、`async-task`、`bimap`、`bindgen`、`block`、`blocking`、`bytemuck`、`cc`、`cfg-if`、`cfg_aliases` 等共 82 个外部依赖

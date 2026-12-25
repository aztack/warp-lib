# `warpui`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**MIT-licensed GPU-accelerated native desktop UI framework (Metal on macOS, wgpu/Vulkan/DX12 on Linux & Windows, plus headless windowless mode).**

| Property | Value |
| --- | --- |
| Package | `warpui` (`v0.0.0`, Rust 2024) |
| Path | `WarpUI/warpui` |
| License | `MIT` |
| Targets | `warpui` (lib), `animated-gradient-text` (example), `animated_images` (example), `autotracking` (example), `blur` (example), `draggable` (example), `example-black-background-box` (example), `flex` (example), `flex-expand` (example), `formatted-text` (example), `frame-capture-test` (example), `image` (example), `list` (example), `manual-scrolling` (example), `percentage` (example), `resizable` (example), `scrolling` (example), `segmented-control` (example), `selectable` (example), `shadows` (example), `slider` (example), `table-sample` (example), `typed_actions` (example), `headless_main_thread` (test) |
| Cargo Features | `defer_scene_build`, `enable-metal-frame-capture`, `experimental-wgpu-renderer`, `fontkit-rasterizer`, `integration_tests`, `log_named_telemetry_events`, `schema_gen`, `settings_value`, `test-util`, `traces` |
| Source Files | 97 Rust files |

## Overview

`warpui` is the platform and GPU rendering layer of **WarpUI** (licensed under **MIT**). It re-exports all of `warpui_core::*` and binds it to native OS windowing, input/IME, clipboard, system font rasterization, and hardware-accelerated shaders.

In addition to the multi-pane workbench in `WarpUI/examples`, this crate ships **22 focused built-in examples** (`flex`, `slider`, `segmented-control`, `table-sample`, `blur`, `shadows`, `draggable`, `typed_actions`, etc.) inside `WarpUI/warpui/examples/`.

## Platform & Rendering Backends

- **macOS (Native Cocoa + Metal)**:
  - Compiles `shaders.metal` at build time via `build.rs` (requires Apple `MetalToolchain` and `MACOSX_DEPLOYMENT_TARGET`, configured automatically by `.cargo/config.toml`).
  - Uses `objc2`/`objc2-metal`/`objc2-app-kit` for zero-overhead native windows, Retina scaling, CoreText glyph rasterization, menus, alerts, and IME marked text.
- **Linux & Windows (winit + wgpu / WGSL)**:
  - Cross-platform Vulkan/DX12/OpenGL rendering via `wgpu` and WGSL shaders (also selectable on macOS via `--features experimental-wgpu-renderer`).
- **Headless / Windowless Runtime (`platform/headless/`)**:
  - `AppBuilder::new_windowless(...)` runs the full `App` event loop, entity graph, timers, and async executor without opening a window — ideal for headless engine hosting (used by `WarpEditor/examples`) and automated CI verification.

## Key Modules

| Module | Responsibility |
| --- | --- |
| `platform/mac/` | Native Cocoa `NSApplication`/`NSWindow`, Metal renderer, CoreText fonts, clipboard, alerts, menus |
| `platform/winit/` & `linux/` & `windows/` | Cross-platform windowing, Wayland/X11/Win32 integrations, wgpu WGSL renderer |
| `platform/headless/` | Windowless `AppBuilder::new_windowless` event loop & mock window delegate |
| `fonts/` | Native font discovery and glyph atlas rasterization (`font-kit` / CoreText / DirectWrite) |
| `rendering/` | GPU texture atlas management, batched quad/glyph/shadow/blur pipelines |
| `windowing/` & `browser.rs` | Multi-window lifecycle, bounds, display metrics, and external URL opening |

## Usage Example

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

## Build & Run Built-in Examples (macOS)

```bash
export PATH="$HOME/.cargo/bin:$PATH"
export SDKROOT=/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk

cargo build -p warpui
cargo run -p warpui --example slider
cargo run -p warpui --example segmented-control
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`command`](../../shared/command/README.md) (`shared/command`, AGPL-3.0-only)
- [`markdown_parser`](../../shared/markdown_parser/README.md) (`shared/markdown_parser`, AGPL-3.0-only)
- [`sum_tree`](../../shared/sum_tree/README.md) (`shared/sum_tree`, AGPL-3.0-only)
- [`warp_errors`](../../shared/warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)
- [`warpui_core`](../warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

- [`warp_editor_examples`](../../WarpEditor/examples/README.md) (`WarpEditor/examples`)
- [`warpui_examples`](../examples/README.md) (`WarpUI/examples`)

### Notable External Crates

`anyhow`, `arboard`, `async-io`, `async-task`, `bimap`, `bindgen`, `block`, `blocking`, `bytemuck`, `cc`, `cfg-if`, `cfg_aliases` (+70 more)

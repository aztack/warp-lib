# `warpui_core`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**MIT 协议的平台无关 UI 运行时核心：Entity-Model-Handle 响应式对象图、类 Flutter 声明式元素树、TUI 字符网格元素、Action/快捷键分发、文本排版与 Scene 渲染指令缓冲。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `warpui_core`（`v0.1.0`，Rust 2024） |
| 目录路径 | `WarpUI/warpui_core` |
| 开源协议 | `MIT` |
| 构建目标 | `warpui_core` (lib)、`tui_file_viewer` (example)、`tui_integration` (test) |
| Cargo Features | `defer_scene_build`、`integration_tests`、`log_named_telemetry_events`、`schema_gen`、`settings_value`、`test-util`、`traces`、`tui` |
| 源码规模 | 183 个 Rust 源文件 |

## 概述

`warpui_core` 是 **WarpUI**（**MIT 协议**）与平台无关的核心层。它通过 **Entity-Model-Handle** 架构解决了 Rust 所有权模型下多向 UI 数据流与事件回调难题，并同时驱动 Warp 的原生 GPU 桌面界面（`warpui`）以及无头终端界面（通过 `tui` Cargo feature 启用）。

## 核心架构概念

### 1. 全局 `App`、Entity 与 Handle
应用中所有带状态的 `View` 与 `Model`（统称 **Entity**）全部由全局 `App` 唯一持有。实体之间不直接持有对方所有权，而是通过轻量引用计数句柄（`ViewHandle<V>`、`ModelHandle<M>`、`WeakViewHandle<V>`）互相引用。

只有在框架提供的上下文回调（`AppContext` / `ModelContext<M>` / `ViewContext<V>`）期间，代码才能通过 `handle.as_ref(ctx)` 或 `handle.update(ctx, ...)` 访问真实对象：

```rust
struct WorkspaceView {
    sessions: Vec<ViewHandle<SessionView>>,
}

impl View for WorkspaceView {
    fn render(&self, ctx: &AppContext) -> Box<dyn Element> {
        let titles: Vec<&str> = self
            .sessions
            .iter()
            .map(|h| h.as_ref(ctx).title())
            .collect();
        // 基于 titles 拼装声明式 Element 树...
        unimplemented!()
    }
}
```

### 2. 响应式订阅、自动追踪与生命周期绑定的异步任务
- Model 通过 `ctx.emit(event)` 发送强类型事件，通过 `ctx.notify()` 触发依赖视图重绘。
- 订阅回调在每轮事件循环末尾由 `flush_effects` 统一冲刷派发，避免重入借用冲突。
- `ctx.spawn(future, |entity, result, ctx| ...)` 将异步后台任务绑定到实体生命周期上：一旦对应 Model/View 被回收，未完成的 Future 会自动取消。

### 3. 声明式 Element、约束布局与硬件无关 `Scene`
- `View::render` 返回一棵轻量的单帧 **Element** 树（类 Flutter 组合风格：`Flex`、`Container`、`ConstrainedBox`、`Expanded`、`Scrollable`、`Stack`、`Text`、`MouseListener`、`Slider`、`SegmentedControl` 等）。
- 状态未变更的 View 会跨帧复用已缓存 Element。
- `Presenter` 完成约束布局与绘制遍历，将矩形、阴影、边框、字形图集与裁剪区写入平台无关的 `Scene`，交由 `warpui` 的 Metal / wgpu 渲染器上屏。

### 4. Action、Keymap 与焦点链分发
- 强类型 `Action` 通过 `Keymap` 绑定到跨平台 `Keystroke`（支持上下文谓词），按键事件沿 `FocusHandle` 焦点链冒泡并命中已注册处理器。

### 5. GUI / TUI 双前端复用
开启 `--features tui` 即可启用 `elements::tui`（`TuiElement`、`TuiBuffer`、`TuiView`），让纯终端控制台程序复用完全一致的 `App`/Entity/Action 编程模型。

## 主要模块

| 模块 | 职责说明 |
| --- | --- |
| `core/` | `App`、`AppContext`、`Entity`、`ModelHandle`、`ViewHandle`、`FocusHandle`、autotracking 与 Action 体系 |
| `elements/` | GUI 布局/绘制基础元素及 `tui/` 字符网格元素库 |
| `ui_components/` | 可复用交互组件（`Slider`、`SegmentedControl` 等） |
| `presenter.rs` & `scene.rs` | 布局/绘制协调器与 GPU `Scene` 图元缓冲 |
| `keymap.rs` & `event.rs` | 跨平台 `Keystroke` 解析、快捷键表与键鼠/输入法事件 |
| `fonts/` & `text_layout/` | 字体族解析、字形整形、自动折行与光标几何计算 |
| `r#async/` | 原生（`async-executor`/`async-io`）与 WASM 前后台任务执行器与 `Timer` |
| `assets/` & `image_cache.rs` | `AssetProvider`、异步 `AssetCache`、SVG（`resvg`）与位图解码缓存 |

## 构建与测试

```bash
cargo build -p warpui_core
cargo build -p warpui_core --features tui
cargo test -p warpui_core
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`markdown_parser`](../../shared/markdown_parser/README.zh.md)（`shared/markdown_parser`，AGPL-3.0-only）
- [`settings_value`](../../shared/settings_value/README.zh.md)（`shared/settings_value`，AGPL-3.0-only）
- [`string-offset`](../../shared/string-offset/README.zh.md)（`shared/string-offset`，AGPL-3.0-only）
- [`sum_tree`](../../shared/sum_tree/README.zh.md)（`shared/sum_tree`，AGPL-3.0-only）
- [`warp_errors`](../../shared/warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）
- [`warp_util`](../../shared/warp_util/README.zh.md)（`shared/warp_util`，AGPL-3.0-only）

### 被以下包依赖

- [`asset_cache`](../../shared/asset_cache/README.zh.md)（`shared/asset_cache`）
- [`settings`](../../shared/settings/README.zh.md)（`shared/settings`）
- [`vim`](../../WarpEditor/vim/README.zh.md)（`WarpEditor/vim`）
- [`warp_assets`](../../shared/warp_assets/README.zh.md)（`shared/warp_assets`）
- [`warp_completer`](../../WarpTerminal/warp_completer/README.zh.md)（`WarpTerminal/warp_completer`）
- [`warp_core`](../../shared/warp_core/README.zh.md)（`shared/warp_core`）
- [`warp_editor`](../../WarpEditor/editor/README.zh.md)（`WarpEditor/editor`）
- [`warp_editor_examples`](../../WarpEditor/examples/README.zh.md)（`WarpEditor/examples`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warpui`](../warpui/README.zh.md)（`WarpUI/warpui`）
- [`warpui_extras`](../../shared/warpui_extras/README.zh.md)（`shared/warpui_extras`）

### 主要第三方依赖

`anyhow`、`arboard`、`async-channel`、`async-executor`、`async-fs`、`async-io`、`async-task`、`bounded-vec-deque`、`bytes`、`cfg-if`、`cfg_aliases`、`chrono` 等共 63 个外部依赖

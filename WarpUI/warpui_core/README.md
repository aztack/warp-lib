# `warpui_core`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**MIT-licensed platform-independent UI runtime core: Entity-Model-Handle reactive graph, Flutter-inspired GUI elements, TUI cell-grid elements, actions/keymaps, text shaping, and scene graph.**

| Property | Value |
| --- | --- |
| Package | `warpui_core` (`v0.1.0`, Rust 2024) |
| Path | `WarpUI/warpui_core` |
| License | `MIT` |
| Targets | `warpui_core` (lib), `tui_file_viewer` (example), `tui_integration` (test) |
| Cargo Features | `defer_scene_build`, `integration_tests`, `log_named_telemetry_events`, `schema_gen`, `settings_value`, `test-util`, `traces`, `tui` |
| Source Files | 183 Rust files |

## Overview

`warpui_core` is the platform-independent heart of **WarpUI** (licensed under **MIT**). It solves Rust's strict single-ownership challenge for complex desktop UIs via an **Entity-Component-Handle** runtime, and powers **both** Warp's GPU desktop GUI (`warpui`) and its headless terminal UI (behind the `tui` Cargo feature).

## Core Architectural Concepts

### 1. Global `App`, Entities, and Handles
All stateful `View`s and `Model`s (collectively **entities**) are owned by a single global `App` store. Entities never own other entities directly; instead, they hold lightweight ref-counted handles (`ViewHandle<V>`, `ModelHandle<M>`, `WeakViewHandle<V>`).

To read or mutate a referenced entity, code borrows a scoped `AppContext` / `ModelContext<M>` / `ViewContext<V>` supplied by the runtime during rendering, event dispatch, or async callbacks:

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
        // Compose declarative elements from titles...
        unimplemented!()
    }
}
```

### 2. Reactive Subscriptions, Autotracking & Async Tasks
- Models emit typed events (`Entity::Event`) via `ctx.emit(...)` and trigger redraws via `ctx.notify()`.
- Views and models subscribe via `ctx.subscribe_to_model` / `ctx.observe`; effects are batched and flushed deterministically on each event-loop turn (`flush_effects`).
- `ctx.spawn(future, |entity, output, ctx| ...)` binds async background work directly to an entity's lifetime — if the entity is dropped, in-flight futures are automatically cancelled.

### 3. Elements, Layout & GPU Scene Graph
- `View::render` produces a tree of lightweight, single-frame **Elements** (Flutter-inspired: `Flex`, `Container`, `ConstrainedBox`, `Expanded`, `Scrollable`, `Stack`, `Text`, `Image`, `MouseListener`, `Slider`, `SegmentedControl`).
- Unchanged views recycle cached elements across frames.
- `Presenter` runs constraint-based layout (`LayoutContext`) and emits draw primitives (quads, shadows, borders, glyphs, sprites, clip bounds) into a hardware-agnostic `Scene` consumed by `warpui`'s Metal/wgpu backend.

### 4. Actions, Keymap & Focus Dispatch
- Typed `Action` structs are bound to `Keystroke` chords in `Keymap` with context predicates.
- Events bubble through the active focus chain (`FocusHandle`), invoking matching action handlers registered on views.

### 5. Dual Front-End Support (GUI + TUI)
Enabling `--features tui` activates `elements::tui` (`TuiElement`, `TuiBuffer`, `TuiView`), allowing console apps to share the exact same `App`/Entity/Action core without any GPU or windowing dependency.

## Key Modules

| Module | Responsibility |
| --- | --- |
| `core/` | `App`, `AppContext`, `Entity`, `ModelHandle`, `ViewHandle`, `FocusHandle`, autotracking, actions |
| `elements/` | GUI layout & paint elements (`Flex`, `Container`, `Text`, `Scrollable`, `MouseListener`) plus `tui/` cell-grid elements |
| `ui_components/` | Reusable interactive widgets (`Slider`, `SegmentedControl`, etc.) |
| `presenter.rs` & `scene.rs` | Two-pass layout/paint presenter and GPU `Scene` primitive buffer (`Border`, `CornerRadius`, `ClipBounds`) |
| `keymap.rs` & `event.rs` | Cross-platform `Keystroke` parsing, keybinding tables, mouse/keyboard/IME events |
| `fonts/` & `text_layout/` | Font family resolution, glyph shaping, line wrapping, and caret geometry |
| `r#async/` | Native (`async-executor`/`async-io`) and WASM foreground/background task executors & `Timer` |
| `assets/` & `image_cache.rs` | `AssetProvider`, async `AssetCache`, SVG (`resvg`) and bitmap decoding |

## Build & Test

```bash
cargo build -p warpui_core
cargo build -p warpui_core --features tui
cargo test -p warpui_core
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`markdown_parser`](../../shared/markdown_parser/README.md) (`shared/markdown_parser`, AGPL-3.0-only)
- [`settings_value`](../../shared/settings_value/README.md) (`shared/settings_value`, AGPL-3.0-only)
- [`string-offset`](../../shared/string-offset/README.md) (`shared/string-offset`, AGPL-3.0-only)
- [`sum_tree`](../../shared/sum_tree/README.md) (`shared/sum_tree`, AGPL-3.0-only)
- [`warp_errors`](../../shared/warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)
- [`warp_util`](../../shared/warp_util/README.md) (`shared/warp_util`, AGPL-3.0-only)

### Used By

- [`asset_cache`](../../shared/asset_cache/README.md) (`shared/asset_cache`)
- [`settings`](../../shared/settings/README.md) (`shared/settings`)
- [`vim`](../../WarpEditor/vim/README.md) (`WarpEditor/vim`)
- [`warp_assets`](../../shared/warp_assets/README.md) (`shared/warp_assets`)
- [`warp_completer`](../../WarpTerminal/warp_completer/README.md) (`WarpTerminal/warp_completer`)
- [`warp_core`](../../shared/warp_core/README.md) (`shared/warp_core`)
- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)
- [`warp_editor_examples`](../../WarpEditor/examples/README.md) (`WarpEditor/examples`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warpui`](../warpui/README.md) (`WarpUI/warpui`)
- [`warpui_extras`](../../shared/warpui_extras/README.md) (`shared/warpui_extras`)

### Notable External Crates

`anyhow`, `arboard`, `async-channel`, `async-executor`, `async-fs`, `async-io`, `async-task`, `bounded-vec-deque`, `bytes`, `cfg-if`, `cfg_aliases`, `chrono` (+51 more)

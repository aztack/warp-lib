# `warpui_examples`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**MIT-licensed multi-pane native Metal GPU Developer Workbench (warpui_workbench) demonstrating Entity-Model-Handle state, tabs, sliders, keyboard actions, and async pipelines.**

| Property | Value |
| --- | --- |
| Package | `warpui_examples` (`v0.1.0`, Rust 2024) |
| Path | `WarpUI/examples` |
| License | `MIT` |
| Targets | `warpui_workbench` (bin) |
| Cargo Features | None |
| Source Files | 3 Rust files |

## Overview

`warpui_examples` builds `warpui_workbench`, a non-trivial multi-pane desktop application built purely on the MIT-licensed `warpui` crate with zero external UI dependencies.

## Features Demonstrated

- **Entity-Model-Handle Architecture (`src/model.rs`)**: `WorkbenchModel` owns task items, active filters, theme/layout parameters, async job statuses, and a live event log, emitting typed `WorkbenchEvent` updates to subscribed views.
- **Three Interactive Tabs (`src/root_view.rs`)**:
  1. **Task Board**: Filterable task list (`All`/`Open`/`Done`), priority/component badges, persistent `MouseStateHandle` hover/click tracking, and keyboard navigation (`Cmd+N`, `j`/`k`, `Space`, `Backspace`).
  2. **Layout & Theme Studio**: Three live `Slider` controls driving real-time card corner radius, spacing, and accent intensity, plus instant Dark/Light theme toggle (`Cmd+T`) and collapsible inspector sidebar (`Cmd+B`).
  3. **Async Job Runner**: Launches a 3-stage concurrent background pipeline using `ctx.spawn` + `warpui::r#async::Timer`, streaming stage completion events into the live sidebar log.
- **Windowless Smoke Verification (`--smoke`)**: Exercises the entire reactive model graph and 3-stage async pipeline headlessly via `AppBuilder::new_windowless`.

## Running

```bash
export PATH="$HOME/.cargo/bin:$PATH"
export SDKROOT=/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk

# Launch the native Metal GPU GUI window
cargo run -p warpui_examples

# Run headless Entity-Model-Handle & async pipeline smoke verification
cargo run -p warpui_examples -- --smoke
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`warpui`](../warpui/README.md) (`WarpUI/warpui`, MIT)

### Used By

Leaf package (top-level application/example binary).

### Notable External Crates

`anyhow`, `env_logger`, `pathfinder_color`, `pathfinder_geometry`

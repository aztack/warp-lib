# `computer_use`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Zero-internal-dependency cross-platform desktop capture, input synthesis, background window control, and action-aware video recording.**

| Property | Value |
| --- | --- |
| Package | `computer_use` (`v0.0.0`, Rust 2024) |
| Path | `WarpComputerUse/computer_use` |
| License | `AGPL-3.0-only` |
| Targets | `computer_use` (lib), `use_computer` (bin) |
| Cargo Features | `test-util` |
| Source Files | 45 Rust files |

## Overview

`computer_use` provides a unified Rust abstraction over OS-native GUI automation and screen capture APIs across **macOS**, **Windows**, and **Linux (X11 & Wayland)**. In `warp-lib`, it has been completely decoupled from all internal Warp crates (`warpui_core`, `command`, `warp_errors`), depending only on standard Tokio, `image`, and OS-binding crates.

It also ships a standalone CLI binary (`use_computer`) for ad-hoc desktop inspection and action execution.

## Core Capabilities

- **Cross-Platform Screen & Window Capture**:
  - **macOS**: CoreGraphics / ScreenCaptureKit per-display and per-window capture, HiDPI scale factor detection (`screenshot_scale_factor`), and background activation tap isolation (`mac/activation.rs`) so an agent can operate on a target window without unnecessarily stealing focus.
  - **Windows**: Win32 GDI/DXGI capture and `SendInput` mouse/keyboard synthesis.
  - **Linux**: Dual backends for **X11** (`x11rb` + XTest) and **Wayland** (`ashpd` XDG Desktop Portal RemoteDesktop + PipeWire).
- **Structured Input Primitives**: `Actor::execute(&TargetedAction)` supports `Target::Screen` or `Target::Window { pid, window_id }` with `Action::{MouseMove, MouseDown, MouseUp, LeftClick, DoubleClick, TripleClick, RightClick, MiddleClick, Drag, Scroll, TypeText, KeyPress, KeyDown, KeyUp, Screenshot, Wait}`.
- **Action-Aware Screen Recording & Post-Processing**: `create_recorder` + `RecordingActionLog` captures real-time video (via `ffmpeg`), logs pointer/key gestures, trims idle gaps, composites smooth cursor-glide and click-ring visual overlays (`overlay.rs`), optionally muxes narration audio (`recording_narration.rs`), and generates video thumbnails (`thumbnail.rs`).
- **Window Enumeration & Background Sessions**: `enumerate_windows`, `background_supported`, and `end_background_session` let callers cleanly target and clean up per-window automation sessions.

## Key Modules & Public API

| Module / File | Responsibility |
| --- | --- |
| `src/lib.rs` | Core traits (`Actor`, `Recorder`), action/target enums (`TargetedAction`, `Action`, `Key`, `WindowInfo`), and platform dispatchers |
| `src/mac/` | macOS `CGEvent` mouse/keyboard synthesis, ScreenCaptureKit/CGWindow screenshots, background activation tap isolation, AV/ffmpeg recording |
| `src/windows/` | Win32 `SendInput`, virtual key mapping, window enumeration, and screen capture |
| `src/linux/x11/` & `wayland/` | X11 XTest/window management and Wayland portal session backends |
| `src/overlay.rs` | Click-ring animations, drag trails, cursor easing, and redacted keystroke pill overlays for recordings |
| `src/recording_*.rs` | Action log grouping, idle-gap trimming, metadata probing, ffmpeg muxing, and narration sync |
| `src/bin/use_computer.rs` | Standalone CLI frontend for direct terminal invocation |

## Usage Example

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
    println!("Visible windows: {}", windows.len());

    let actor = create_actor()?;
    let result = actor.execute(&TargetedAction {
        target: Target::Screen,
        action: Action::Screenshot { region: None },
        owner: Some("my-agent".into()),
    }).await?;
    println!("Captured frame: {result:?}");
    Ok(())
}
```

## Build & Test

```bash
cargo build -p computer_use
cargo test -p computer_use
cargo run -p computer_use --bin use_computer -- --help
```

## Workspace Relationships

### Internal Workspace Dependencies

None — this crate has **zero internal workspace dependencies**.

### Used By

- [`computer_use_mcp`](../computer_use_mcp/README.md) (`WarpComputerUse/computer_use_mcp`)
- [`warp_computer_use_examples`](../examples/README.md) (`WarpComputerUse/examples`)

### Notable External Crates

`anyhow`, `ashpd`, `async-trait`, `cfg-if`, `cfg_aliases`, `clap`, `dispatch2`, `futures`, `image`, `instant`, `libc`, `log` (+16 more)

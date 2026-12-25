# `computer_use_mcp`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Model Context Protocol (MCP) stdio server bridging external AI agent harnesses to computer_use with automatic coordinate scaling and key-dialect translation.**

| Property | Value |
| --- | --- |
| Package | `computer_use_mcp` (`v0.0.0`, Rust 2024) |
| Path | `WarpComputerUse/computer_use_mcp` |
| License | `AGPL-3.0-only` |
| Targets | `computer_use_mcp` (lib) |
| Cargo Features | None |
| Source Files | 10 Rust files |

## Overview

`computer_use_mcp` turns `computer_use` into a standards-compliant **MCP (Model Context Protocol)** server over stdio (built on `rmcp`). Instead of forcing an AI model to deal with raw Retina pixel coordinates or OS-specific virtual keycodes, this crate owns the entire translation layer between vision models and the local OS.

Like `computer_use`, it has **zero dependencies on `shared/` crates** and can be embedded directly into any MCP host or standalone binary.

## Runtime Architecture & Safety Mechanics

1. **Deterministic Vision Coordinate Scaling (`coords.rs`)**:
   - Vision models perform best within fixed image budgets (Anthropic `1568px` long edge / `1.15M` pixel cap, OpenAI `1600px` / `10.24M` cap via `ImageConstraints`).
   - Every screenshot is downscaled deterministically and its exact native/scaled geometry is cached in the session.
   - Incoming model coordinates (`(x, y)`) are validated against image bounds and mapped back to exact native screen pixels — including region-zoom screenshots (`zoom`) that preserve the full-screen coordinate space.
2. **Key Dialect Normalization (`keys.rs`)**:
   - Translates model key names (`KeyDialect`: Anthropic vs OpenAI/DOM-style conventions, e.g., `Return`, `BackSpace`, `Delete`, chords like `cmd+shift+p`) into platform-correct `computer_use::Key` events.
3. **Stateful Session Safety (`session.rs`)**:
   - Tracks held mouse buttons and pressed modifier keys; if an action fails or the session terminates, all held buttons/keys are automatically released so the user's desktop is never left stuck.
   - Enforces bounded wait durations, click-count caps, and post-action settle delays before returning the updated screenshot.
4. **Recording & Artifact Publishing (`recording.rs`, `publish.rs`)**:
   - Optionally exposes video recording start/stop/narrate tools and screenshot reporting when configured in `ComputerUseMcpConfig`.

## Modules & Public API

| Module | Key Exports / Role |
| --- | --- |
| `stdio.rs` | `run_stdio(ComputerUseMcpConfig)` — spins up a dedicated single-thread Tokio runtime and serves MCP JSON-RPC over stdin/stdout |
| `server.rs` | `ComputerUseMcpServer` — `rmcp` tool definitions, JSON Schema generation (`schemars`), and tool dispatch |
| `session.rs` | Stateful session lifecycle, cached display geometry, auto-release on error/drop |
| `actions.rs` | Action execution pipeline (click/drag/scroll/type/key/zoom/wait + settle + screenshot) |
| `coords.rs` | `ImageConstraints` and lossless `model <-> native` coordinate transformations |
| `keys.rs` | `KeyDialect` and key chord parser |
| `recording.rs` & `publish.rs` | `RecordingDestination`, `NarrationResponse`, `ScreenshotDestination` |

## Usage Example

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
    // Note: run_stdio creates its own Tokio runtime; call from a synchronous entry point.
    run_stdio(config)
}
```

## Build & Test

```bash
cargo build -p computer_use_mcp
cargo test -p computer_use_mcp
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`computer_use`](../computer_use/README.md) (`WarpComputerUse/computer_use`, AGPL-3.0-only)

### Used By

- [`warp_computer_use_examples`](../examples/README.md) (`WarpComputerUse/examples`)

### Notable External Crates

`anyhow`, `base64`, `libc`, `log`, `rmcp`, `schemars`, `serde`, `serde_json`, `tempfile`, `tokio`

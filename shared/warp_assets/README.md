# `warp_assets`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Compile-time embedded SVG icons, fonts, and bundled assets implementing warpui_core::AssetProvider via rust-embed.**

| Property | Value |
| --- | --- |
| Package | `warp_assets` (`v0.0.0`, Rust 2024) |
| Path | `shared/warp_assets` |
| License | `AGPL-3.0-only` |
| Targets | `warp_assets` (lib) |
| Cargo Features | `standalone` |
| Source Files | 1 Rust files |

## Overview

`warp_assets` embeds Warp's bundled UI/terminal assets (SVGs, icons, themes under `assets/bundled/`) directly into the compiled binary via `rust-embed::RustEmbed` and exposes them through `warpui_core::AssetProvider`.

In `warp-lib`, assets are stored self-contained inside `shared/warp_assets/assets/` (decoupled from upstream `app/assets/`). The `standalone` Cargo feature excludes `async/**` imagery for smaller headless CLI binaries.

## Usage Example

```rust
use warpui_core::AssetProvider;
let bytes = warp_assets::Assets.get("bundled/svg/check-thick.svg")?;
assert!(!bytes.is_empty());
```

## Build & Test

```bash
cargo build -p warp_assets
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)

### Notable External Crates

`anyhow`, `rust-embed`

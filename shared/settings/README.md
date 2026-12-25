# `settings`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Declarative setting registration macros, reactive SettingsManager, TOML/JSON schema export, and cloud/local sync policies.**

| Property | Value |
| --- | --- |
| Package | `settings` (`v0.0.0`, Rust 2024) |
| Path | `shared/settings` |
| License | `AGPL-3.0-only` |
| Targets | `settings` (lib) |
| Cargo Features | `integration_tests` |
| Source Files | 6 Rust files |

## Overview

`settings` provides Warp's declarative settings architecture built atop `settings_value`, `warpui_extras`, and `inventory`. Each setting declares its TOML path (e.g., `appearance.text.font_name`), default value, supported platforms, surface visibility (`SettingSurfaces`), and cloud-sync policy once via macros, and is automatically discovered at runtime by `SettingsManager`.

## Key Modules & Types

- **`manager.rs`**: `SettingsManager` — reactive `warpui_core` model managing reads, writes, change events (`SettingChangeEvent`), and persistence routing (`PublicPreferences`, `PrivatePreferences`, `SecureSetting`).
- **`macros.rs` & `registration.rs`**: Declarative setting registration via `inventory` and `SettingSection` grouping.
- **`schema.rs`**: Generates JSON Schema (`schemars`) covering all registered settings for validation and editor autocomplete.

## Build & Test

```bash
cargo test -p settings
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`settings_value`](../settings_value/README.md) (`shared/settings_value`, AGPL-3.0-only)
- [`warp_errors`](../warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)
- [`warp_features`](../warp_features/README.md) (`shared/warp_features`, AGPL-3.0-only)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)
- [`warpui_extras`](../warpui_extras/README.md) (`shared/warpui_extras`, AGPL-3.0-only)

### Used By

- [`warp_core`](../warp_core/README.md) (`shared/warp_core`)

### Notable External Crates

`anyhow`, `concat-idents`, `inventory`, `log`, `schemars`, `serde`, `serde_json`

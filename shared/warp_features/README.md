# `warp_features`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Zero-internal-dependency runtime feature flag registry with atomic lock-free reads, channel flag tiers, user overrides, and test guards.**

| Property | Value |
| --- | --- |
| Package | `warp_features` (`v0.0.0`, Rust 2024) |
| Path | `shared/warp_features` |
| License | `AGPL-3.0-only` |
| Targets | `warp_features` (lib) |
| Cargo Features | `integration_tests`, `test-util` |
| Source Files | 1 Rust files |

## Overview

`warp_features` provides Warp's compile-time-enumerated, runtime-toggleable `FeatureFlag` system. Reading a flag is a single relaxed atomic load (`FLAG_STATES`) overlaid with optional per-user preferences (`USER_PREFERENCE_MAP`) and thread-local test overrides.

## Runtime Initialization Requirement

In debug builds (without `test-util`), `FeatureFlag::is_enabled()` asserts that `warp_features::mark_initialized()` has been called once at process startup. Standalone consumers of `warp_editor` or `warp_terminal` should initialize flags early in `main()`:

```rust
for flag in warp_features::RELEASE_FLAGS {
    flag.set_enabled(true);
}
warp_features::mark_initialized();
```

## Key Exports

- **`FeatureFlag`**: Enum of all feature flags with `is_enabled()`, `set_enabled(bool)`, `set_user_preference(bool)`, and `flag_description()`.
- **Tier Constants**: `DEBUG_FLAGS`, `LOCAL_FLAGS`, `DOGFOOD_FLAGS`, `PREVIEW_FLAGS`, `RELEASE_FLAGS`, `RUNTIME_FEATURE_FLAGS`.
- **`mark_initialized()`**: Signals global flag initialization complete.

## Build & Test

```bash
cargo test -p warp_features
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

- [`settings`](../settings/README.md) (`shared/settings`)
- [`warp_cli`](../warp_cli/README.md) (`shared/warp_cli`)
- [`warp_completer`](../../WarpTerminal/warp_completer/README.md) (`WarpTerminal/warp_completer`)
- [`warp_core`](../warp_core/README.md) (`shared/warp_core`)
- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)
- [`warp_editor_examples`](../../WarpEditor/examples/README.md) (`WarpEditor/examples`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warp_terminal_examples`](../../WarpTerminal/examples/README.md) (`WarpTerminal/examples`)

### Notable External Crates

`enum-iterator`

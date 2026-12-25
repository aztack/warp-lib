# `settings_value_derive`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Procedural macro implementing #[derive(SettingsValue)] for human-friendly TOML/JSON setting serialization.**

| Property | Value |
| --- | --- |
| Package | `settings_value_derive` (`v0.0.0`, Rust 2024) |
| Path | `shared/settings_value_derive` |
| License | `AGPL-3.0-only` |
| Targets | `settings_value_derive` (proc-macro) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`settings_value_derive` is a zero-internal-dependency `proc-macro` crate generating `settings_value::SettingsValue` implementations:
- **Enums**: Converts variant names to `snake_case` and recursively calls `to_file_value` / `from_file_value` on tuple/struct payload fields.
- **Structs**: Serializes and deserializes every field recursively into human-readable TOML-compatible JSON values.

## Usage Example

```rust
use settings_value::SettingsValue;

#[derive(SettingsValue, Clone, Debug, PartialEq)]
enum CursorShape {
    Block,
    VerticalBar,
    Underline,
}
```

## Build & Test

```bash
cargo build -p settings_value_derive
cargo test -p settings_value --features derive
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

- [`settings_value`](../settings_value/README.md) (`shared/settings_value`)

### Notable External Crates

`convert_case`, `proc-macro2`, `quote`, `syn`

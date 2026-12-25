# `virtual-fs`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Zero-internal-dependency temporary filesystem harness for isolated integration and Linux UI tests.**

| Property | Value |
| --- | --- |
| Package | `virtual-fs` (`v0.1.0`, Rust 2024) |
| Path | `shared/virtual_fs` |
| License | `AGPL-3.0-only` |
| Targets | `virtual_fs` (lib) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`virtual-fs` (`shared/virtual_fs`) provides a lightweight `tempfile::TempDir`-backed virtual filesystem fixture builder used by `warpui`'s Linux/FreeBSD test targets.

## Key Exports

- **`VirtualFS`**: Scoped temporary root directory (`VirtualFS::test(tag, |dirs, fs| ...)`) cleaned up automatically on drop.
- **`Dirs`**: Exposes canonicalized `root` and `tests` paths.
- **`Stub`**: Declarative fixture files (`FileWithContent`, `FileWithContentToBeTrimmed`, `EmptyFile`, Unix `MockExecutable`).

## Build & Test

```bash
cargo test -p virtual-fs
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

Used by workspace dev/test targets or platform-conditional dependencies.

### Notable External Crates

`dunce`, `getset`, `tempfile`

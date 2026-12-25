# `warp_util`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Cross-cutting utilities shared across Warp crates: cross-OS/remote path normalization, shell escaping, Git worktree helpers, content versioning, and cancellation guards.**

| Property | Value |
| --- | --- |
| Package | `warp_util` (`v0.1.0`, Rust 2024) |
| Path | `shared/warp_util` |
| License | `AGPL-3.0-only` |
| Targets | `warp_util` (lib) |
| Cargo Features | None |
| Source Files | 19 Rust files |

## Overview

`warp_util` holds reusable low-level helpers shared by `warpui_core`, `warp_core`, `warp_editor`, `warp_terminal`, and `warp_completer`.

## Key Modules

| Module | Responsibility |
| --- | --- |
| `path.rs` & `standardized_path.rs` | `ShellFamily` (`Posix`/`PowerShell`), `EscapeChar`, tilde/env expansion, Windows path normalization |
| `local_or_remote_path.rs` & `remote_path.rs` | Unified representation for local vs SSH/container remote paths |
| `file.rs` & `file_type.rs` | Binary/text inspection (`content_inspector`), executable checks, atomic helpers |
| `git.rs` & `worktree_names.rs` | Lightweight Git repository & worktree helpers |
| `content_version.rs` & `hashed.rs` | Content version tokens and pre-hashed keys |
| `on_cancel.rs` & `sync.rs` & `lazy.rs` | RAII drop/cancellation guards, sync primitives, lazy helpers |
| `host_id.rs` & `user_input.rs` | Machine/host identifiers and input sanitization |

## Build & Test

```bash
cargo test -p warp_util
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`command`](../command/README.md) (`shared/command`, AGPL-3.0-only)
- [`warp_errors`](../warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)

### Used By

- [`warp_cli`](../warp_cli/README.md) (`shared/warp_cli`)
- [`warp_completer`](../../WarpTerminal/warp_completer/README.md) (`WarpTerminal/warp_completer`)
- [`warp_core`](../warp_core/README.md) (`shared/warp_core`)
- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warp_terminal_examples`](../../WarpTerminal/examples/README.md) (`WarpTerminal/examples`)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`)

### Notable External Crates

`anyhow`, `content_inspector`, `directories`, `dirs`, `dunce`, `event-listener`, `futures-util`, `gloo`, `hex`, `is_executable`, `itertools`, `lazy_static` (+12 more)

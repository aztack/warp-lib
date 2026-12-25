# `warp_terminal`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Block-oriented VT100/ANSI/TrueColor/OSC-8 terminal emulation engine, local/remote PTY runtime, scrollback storage, cell-grid regex search, and integrated secret obfuscation.**

| Property | Value |
| --- | --- |
| Package | `warp_terminal` (`v0.0.0`, Rust 2024) |
| Path | `WarpTerminal/warp_terminal` |
| License | `AGPL-3.0-only` |
| Targets | `warp_terminal` (lib) |
| Cargo Features | `crash_reporting`, `integration_tests`, `local_fs`, `local_tty`, `remote_tty`, `test-util`, `tui` |
| Source Files | 90 Rust files |

## Overview

`warp_terminal` is Warp's core terminal emulation and PTY execution crate. Rather than treating terminal output as one monolithic scrollback canvas, it models each command invocation as an independent **`BlockGrid`** with its own cell storage, hyperlink registry, cursor state, secret-redaction metadata, reflowable resize, and block splitting.

## Core Capabilities & Runtime Architecture

1. **ANSI / VT100 State Machine (`model/ansi/`)**:
   - Powered by Warp's forked `vte` parser (`ansi::Processor::parse_bytes`).
   - Handles 24-bit TrueColor & 256-color SGR attributes, cursor addressing, carriage-return/erase-line overwrites (`[2K`), alternate screen buffers, bracketed paste, CJK/emoji wide graphemes, and OSC-8 clickable hyperlinks (`HyperlinkRegistry`).
2. **Block-Oriented Cell Storage (`model/blockgrid.rs`, `model/grid/`)**:
   - `BlockGrid` wraps `GridHandler` backed by `GridStorage` / `FlatStorage` (compact attribute run-length maps for memory-efficient scrollback).
   - Supports live reflow on `resize(SizeInfo)`, clean partitioning via `split(NonZeroUsize)`, and streaming cell-grid regex search via `find(&RegexDFAs)` without copying the grid into a string.
3. **Integrated Secret Redaction (`model/secrets.rs`, `model/grid/secrets.rs`)**:
   - When configured with `ObfuscateSecrets::Yes` (or `Strikethrough` / `AlwaysShow`), scans grid cells using `secret_redaction`'s compiled DFAs and exposes separate safe (`contents_to_string_force_secrets_obfuscated`) vs privileged (`contents_to_string_with_secrets_unobfuscated`) export views.
4. **Cross-Platform PTY Runtime & Shell Bootstrap (`local_tty/`, `shell/`, `bootstrap.rs`)**:
   - Unix PTY (`local_tty/unix.rs`, `mio` event loop, signal handling, detachable terminal server protocol in `local_tty/server/`), Windows ConPTY (`local_tty/windows/`), and Docker sandbox spawner (`local_tty/docker_sandbox.rs`).
   - Shell integration scripts and OSC hook parsing for zsh, bash, fish, and PowerShell.

> **Standalone Host Note**: Initialize `warp_features::mark_initialized()` once at startup in debug builds before instantiating `BlockGrid`.

## Key Modules

| Module | Responsibility |
| --- | --- |
| `model/blockgrid.rs` | `BlockGrid` — per-command terminal block with resize, split, find, and secret-aware string export |
| `model/ansi/` | `Processor`, CSI/OSC/DCS handlers, SGR colors, and terminal mode flags |
| `model/grid/` | `GridHandler`, `GridStorage`, `FlatStorage`, grapheme/selection cursors, reflow, hyperlink registry |
| `local_tty/` | Unix/Windows PTY spawning, async event loop, terminal server IPC protocol, PTY recorder |
| `shell/` & `bootstrap.rs` | Shell detection, RC bootstrapping, and shell integration hooks |
| `event.rs` & `event_listener.rs` | `ChannelEventListener` bridging PTY background threads to UI/runtime consumers |
| `runtime.rs` & `writeable_pty.rs` | `SizeInfo` and PTY write abstractions |

## Cargo Features

`local_tty`, `remote_tty`, `local_fs`, `tui`, `crash_reporting`, `integration_tests`, `test-util`.

## Build & Test

```bash
cargo build -p warp_terminal
cargo test -p warp_terminal
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`channel_versions`](../../shared/channel_versions/README.md) (`shared/channel_versions`, AGPL-3.0-only)
- [`command`](../../shared/command/README.md) (`shared/command`, AGPL-3.0-only)
- [`regex_dfas`](../../shared/regex_dfas/README.md) (`shared/regex_dfas`, AGPL-3.0-only)
- [`secret_redaction`](../secret_redaction/README.md) (`WarpTerminal/secret_redaction`, AGPL-3.0-only)
- [`string-offset`](../../shared/string-offset/README.md) (`shared/string-offset`, AGPL-3.0-only)
- [`warp_assets`](../../shared/warp_assets/README.md) (`shared/warp_assets`, AGPL-3.0-only)
- [`warp_cli`](../../shared/warp_cli/README.md) (`shared/warp_cli`, AGPL-3.0-only)
- [`warp_completer`](../warp_completer/README.md) (`WarpTerminal/warp_completer`, AGPL-3.0-only)
- [`warp_core`](../../shared/warp_core/README.md) (`shared/warp_core`, AGPL-3.0-only)
- [`warp_errors`](../../shared/warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)
- [`warp_features`](../../shared/warp_features/README.md) (`shared/warp_features`, AGPL-3.0-only)
- [`warp_isolation_platform`](../../shared/isolation_platform/README.md) (`shared/isolation_platform`, AGPL-3.0-only)
- [`warp_util`](../../shared/warp_util/README.md) (`shared/warp_util`, AGPL-3.0-only)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

- [`warp_terminal_examples`](../examples/README.md) (`WarpTerminal/examples`)

### Notable External Crates

`anyhow`, `async-broadcast`, `async-channel`, `async-io`, `base64`, `bimap`, `bincode`, `bitflags`, `bitflags-serde-legacy`, `bounded-vec-deque`, `byte-unit`, `bytemuck` (+50 more)

# `warp_terminal_examples`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Runnable block-oriented terminal showcase (block_terminal_runner) combining VT100 BlockGrid emulation, real Unix PTY execution with live secret redaction, and semantic CLI completion.**

| Property | Value |
| --- | --- |
| Package | `warp_terminal_examples` (`v0.1.0`, Rust 2024) |
| Path | `WarpTerminal/examples` |
| License | `AGPL-3.0-only` |
| Targets | `block_terminal_runner` (bin) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`warp_terminal_examples` builds the `block_terminal_runner` binary, showcasing how `warp_terminal`, `secret_redaction`, and `warp_completer` work together in a standalone host.

## Subcommands & Demo Stages

- **`demo`** (default) runs 3 end-to-end stages:
  1. **VT100 / TrueColor / Line-Rewrite / OSC-8 / CJK BlockGrid Emulation**: Feeds rich ANSI escape streams into `BlockGrid` via `ansi::Processor::parse_bytes`, verifies progress-bar overwrites (`[2K`), runs cell-grid `RegexDFAs` search (`grid.find`), reflows from 100 -> 48 columns (`grid.resize`), and splits the block cleanly into two independent grids (`grid.split`).
  2. **Real Unix PTY Execution + Live Secret Redaction**: Opens a real Unix PTY via `nix::pty::openpty`, spawns `/bin/sh` emitting synthetic AWS, API key, Bearer, and Enterprise tokens, parses live PTY bytes into an `ObfuscateSecrets::Yes` `BlockGrid`, compares redacted vs unobfuscated views, and demonstrates standalone Enterprise/User secret level detection.
  3. **Semantic CLI Completion Engine**: Implements a real filesystem + alias + env `LocalCompletionContext` over `CommandRegistry::global_instance()` and queries `git che`, `docker run --`, `cargo bu`, alias expansion `gs --`, and local path completion `cat ./`.
- **`exec "<command>" [--cols 100] [--rows 30] [--redact]`**: Runs any shell command inside a real Unix PTY into a `BlockGrid` with optional live secret redaction.
- **`complete "<line>"`**: Queries Warp's bundled completion engine for any partial command line.

## Running

```bash
cargo run -p warp_terminal_examples -- demo
cargo run -p warp_terminal_examples -- exec "printf '\033[32mHello from PTY\033[0m\n' && uname -a"
cargo run -p warp_terminal_examples -- complete "docker run --"
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`regex_dfas`](../../shared/regex_dfas/README.md) (`shared/regex_dfas`, AGPL-3.0-only)
- [`secret_redaction`](../secret_redaction/README.md) (`WarpTerminal/secret_redaction`, AGPL-3.0-only)
- [`warp_completer`](../warp_completer/README.md) (`WarpTerminal/warp_completer`, AGPL-3.0-only)
- [`warp_features`](../../shared/warp_features/README.md) (`shared/warp_features`, AGPL-3.0-only)
- [`warp_terminal`](../warp_terminal/README.md) (`WarpTerminal/warp_terminal`, AGPL-3.0-only)
- [`warp_util`](../../shared/warp_util/README.md) (`shared/warp_util`, AGPL-3.0-only)

### Used By

Leaf package (top-level application/example binary).

### Notable External Crates

`anyhow`, `async-broadcast`, `async-channel`, `async-trait`, `clap`, `env_logger`, `nix`, `regex`, `smol_str`, `tokio`, `typed-path`

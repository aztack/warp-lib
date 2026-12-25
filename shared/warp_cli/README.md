# `warp_cli`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Clap-based CLI argument definitions, worker subcommand routing, shell completion generation, and JSON/jaq output filtering.**

| Property | Value |
| --- | --- |
| Package | `warp_cli` (`v0.0.0`, Rust 2024) |
| Path | `shared/warp_cli` |
| License | `AGPL-3.0-only` |
| Targets | `warp_cli` (lib) |
| Cargo Features | `integration_tests` |
| Source Files | 32 Rust files |

## Overview

`warp_cli` defines Warp's complete `clap` CLI grammar — covering desktop launch flags (`AppArgs`), background worker invocations (`WorkerCommand` such as `terminal-server` and `ripgrep-search`), `local_control` subcommands, MCP/agent/skill/model CLI surfaces, shell completion generation (`clap_complete`), and `jq`-style JSON filtering (`jaq-all`).

Both `warp_terminal` (for `TerminalServerArgs` and worker spawning) and `warp_completer` (for self-completions) depend on this crate.

## Key Modules & Exports

- **`Args` / `AppArgs` / `WorkerCommand` / `TerminalServerArgs`**: Top-level CLI parsers and internal worker dispatchers.
- **`completions.rs`**: Generates completion scripts for zsh, bash, fish, and PowerShell.
- **`json_filter.rs`**: Evaluates `jq` filter expressions via `jaq-all`.
- **`local_control/`**, **`computer_use_mcp.rs`**, **`agent.rs`**, **`mcp.rs`**, **`model.rs`**, **`provider.rs`**: Subcommand schemas.

## Build & Test

```bash
cargo test -p warp_cli
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`local_control`](../local_control/README.md) (`shared/local_control`, AGPL-3.0-only)
- [`warp_core`](../warp_core/README.md) (`shared/warp_core`, AGPL-3.0-only)
- [`warp_features`](../warp_features/README.md) (`shared/warp_features`, AGPL-3.0-only)
- [`warp_util`](../warp_util/README.md) (`shared/warp_util`, AGPL-3.0-only)

### Used By

- [`warp_completer`](../../WarpTerminal/warp_completer/README.md) (`WarpTerminal/warp_completer`)
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)

### Notable External Crates

`anyhow`, `cfg-if`, `cfg_aliases`, `chrono`, `clap`, `clap_complete`, `color-print`, `humantime`, `jaq-all`, `serde`, `serde_json`, `url` (+2 more)

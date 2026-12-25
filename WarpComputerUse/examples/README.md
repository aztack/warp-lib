# `warp_computer_use_examples`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Runnable CLI showcase (computer_use_studio) exercising desktop inspection, coordinate scaling matrices, window capture, JSON workflow scripting, and live MCP serving.**

| Property | Value |
| --- | --- |
| Package | `warp_computer_use_examples` (`v0.1.0`, Rust 2024) |
| Path | `WarpComputerUse/examples` |
| License | `AGPL-3.0-only` |
| Targets | `computer_use_studio` (bin) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`warp_computer_use_examples` builds the `computer_use_studio` binary to demonstrate real-world usage of both `computer_use` and `computer_use_mcp`.

## Subcommands

| Subcommand | Description |
| --- | --- |
| `inspect [--json] [--app <filter>]` | Probes platform capabilities, enumerates all live OS windows grouped by application, and prints the Anthropic (`1568/1.15M`) and OpenAI (`1600/10.24M`) coordinate scaling matrices for 1080p, Retina 14", 4K, and 5K displays. |
| `capture <out.png> [--app ... | --pid ... --window-id ...] [--region x1,y1,x2,y2] [--preset anthropic|openai]` | Captures full screen or a background application window to PNG and runs a `Model <-> Native` coordinate round-trip accuracy check. |
| `run-script <workflow.json> [--live]` | Parses and validates a declarative JSON `TargetedAction` workflow (dry-run by default; pass `--live` to execute real actions and tear down background sessions via `end_background_session`). Includes `sample_workflow.json`. |
| `mcp-stdio [--preset anthropic|openai] [--settle-ms 250] [--record-dir <dir>]` | Launches a real MCP stdio server ready to plug into any MCP-compatible AI client. |

## Running

```bash
# Safe read-only desktop & coordinate scaling inspection
cargo run -p warp_computer_use_examples -- inspect

# Validate the bundled JSON workflow (dry-run; no OS input injected)
cargo run -p warp_computer_use_examples -- run-script WarpComputerUse/examples/sample_workflow.json

# Capture a screenshot with coordinate round-trip check (requires Screen Recording permission on macOS)
cargo run -p warp_computer_use_examples -- capture /tmp/desktop.png --preset anthropic

# Launch live MCP stdio server
cargo run -p warp_computer_use_examples -- mcp-stdio --preset anthropic
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`computer_use`](../computer_use/README.md) (`WarpComputerUse/computer_use`, AGPL-3.0-only)
- [`computer_use_mcp`](../computer_use_mcp/README.md) (`WarpComputerUse/computer_use_mcp`, AGPL-3.0-only)

### Used By

Leaf package (top-level application/example binary).

### Notable External Crates

`anyhow`, `clap`, `env_logger`, `serde`, `serde_json`, `tokio`

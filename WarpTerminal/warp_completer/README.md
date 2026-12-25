# `warp_completer`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Semantic CLI autocomplete engine powered by 400+ bundled command specifications, shell alias expansion, fuzzy ranking, filesystem path completion, and dynamic command generators.**

| Property | Value |
| --- | --- |
| Package | `warp_completer` (`v0.1.0`, Rust 2024) |
| Path | `WarpTerminal/warp_completer` |
| License | `AGPL-3.0-only` |
| Targets | `warp_completer` (lib) |
| Cargo Features | `test-util` |
| Source Files | 43 Rust files |

## Overview

`warp_completer` is Warp's standalone semantic shell completion engine. Given a partial command line, cursor position, and a host-supplied `CompletionContext`, it parses shell syntax (pipelines, quotes, env assignments, aliases), resolves the matching specification from Warp's bundled **400+ command signature registry** (`warp-command-signatures`), and returns ranked `SuggestionResults` with exact replacement spans and inline descriptions.

## Core Capabilities

- **Shell-Aware Lexing & Command Parsing (`parsers/`)**: Handles pipes (`|`), logical chains (`&&`/`||`), subshells, leading env vars (`FOO=1 cmd`), quoting, and escaping across POSIX and PowerShell (`ShellFamily`).
- **Built-in Spec Registry (`signatures/`)**: `CommandRegistry::global_instance()` loads hundreds of CLI specs (`git`, `docker`, `cargo`, `kubectl`, `npm`, `aws`, etc.) with subcommands, flags, argument types, and documentation strings.
- **Alias & Abbreviation Expansion (`completer/suggest/alias.rs`)**: Transparently expands aliases such as `gs -> git status` so typing `gs --` completes `git status` flags directly.
- **Pluggable Host Contexts (`completer/context/mod.rs`)**:
  - `CompletionContext`: supplies top-level commands, aliases, functions, builtins, env var names, and the `CommandRegistry`.
  - `PathCompletionContext`: async directory listing, `pwd`, `HOME`, `CDPATH`, and OS path separators for smart file/directory completions.
  - `GeneratorContext` (optional): executes dynamic completion generators (e.g., listing live git branches or docker containers).
- **Token Description API (`completer::describe`)**: Annotates every token in a parsed buffer (`ParsedTokenData`) for syntax-aware tooltips and help overlays.

## Usage Example

```rust
use warp_completer::completer::{CompleterOptions, suggestions};

async fn complete_line<C: warp_completer::completer::CompletionContext>(
    line: &str,
    ctx: &C,
) {
    if let Some(res) = suggestions(line, line.len(), None, CompleterOptions::default(), ctx).await {
        for item in res.suggestions.iter().take(5) {
            println!("{} — {:?}", item.suggestion.display, item.suggestion.description);
        }
    }
}
```

## Build & Test

```bash
cargo build -p warp_completer
cargo test -p warp_completer
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`command`](../../shared/command/README.md) (`shared/command`, AGPL-3.0-only)
- [`fuzzy_match`](../../shared/fuzzy_match/README.md) (`shared/fuzzy_match`, AGPL-3.0-only)
- [`string-offset`](../../shared/string-offset/README.md) (`shared/string-offset`, AGPL-3.0-only)
- [`warp_cli`](../../shared/warp_cli/README.md) (`shared/warp_cli`, AGPL-3.0-only)
- [`warp_core`](../../shared/warp_core/README.md) (`shared/warp_core`, AGPL-3.0-only)
- [`warp_features`](../../shared/warp_features/README.md) (`shared/warp_features`, AGPL-3.0-only)
- [`warp_util`](../../shared/warp_util/README.md) (`shared/warp_util`, AGPL-3.0-only)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

- [`warp_terminal`](../warp_terminal/README.md) (`WarpTerminal/warp_terminal`)
- [`warp_terminal_examples`](../examples/README.md) (`WarpTerminal/examples`)

### Notable External Crates

`anyhow`, `async-recursion`, `async-trait`, `clap`, `dirs`, `futures`, `getset`, `instant`, `itertools`, `lazy_static`, `log`, `memo-map` (+6 more)

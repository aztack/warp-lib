# warp-lib

> [中文文档](./README.zh.md) · [**Interactive Architecture & Runtime Map (`architecture.html`)**](./architecture.html)

Standalone reusable Rust libraries extracted from [warpdotdev/warp](https://github.com/warpdotdev/warp), organized into four top-level library suites with non-trivial, compilable, runnable examples and comprehensive bilingual documentation for all 36 workspace Cargo packages.

## Top-Level Library Suites

| Suite | Extracted Crates | License | Example Binary | Highlights |
| --- | --- | --- | --- | --- |
| **WarpComputerUse** | [`computer_use`](./WarpComputerUse/computer_use/README.md), [`computer_use_mcp`](./WarpComputerUse/computer_use_mcp/README.md) | AGPL-3.0-only | [`computer_use_studio`](./WarpComputerUse/examples/README.md) | **Zero internal `shared/` dependencies.** Cross-platform capture, mouse/keyboard synthesis, background window control, Anthropic/OpenAI vision coordinate scaling, and MCP stdio server. |
| **WarpUI** | [`warpui_core`](./WarpUI/warpui_core/README.md), [`warpui`](./WarpUI/warpui/README.md) | **MIT** | [`warpui_workbench`](./WarpUI/examples/README.md) | Native Metal / wgpu GPU desktop UI framework with Entity-Model-Handle reactive graph, Flutter-inspired layout, TUI cell-grid mode, and headless runtime. |
| **WarpEditor** | [`warp_editor`](./WarpEditor/editor/README.md), [`vim`](./WarpEditor/vim/README.md) | AGPL-3.0-only | [`editor_engine_lab`](./WarpEditor/examples/README.md) | `SumTree` B-tree Rope rich-text & Markdown editor with lazy-DFA regex search, multi-cursor anchors, Histogram incremental diff, undo/redo, and Vim FSA. |
| **WarpTerminal** | [`warp_terminal`](./WarpTerminal/warp_terminal/README.md), [`warp_completer`](./WarpTerminal/warp_completer/README.md), [`secret_redaction`](./WarpTerminal/secret_redaction/README.md) | AGPL-3.0-only | [`block_terminal_runner`](./WarpTerminal/examples/README.md) | Block-oriented VT100/TrueColor/OSC-8 emulator (`BlockGrid`), Unix/Windows PTY runtime, live cell-grid secret redaction, and 400+ spec semantic CLI completer. |
| **Shared Foundation** | 23 minimal workspace crates under `shared/` | AGPL-3.0-only | — | Reusable primitives (`sum_tree`, `string-offset`, `regex_dfas`, `fuzzy_match`, `markdown_parser`, `settings`, `warp_core`, etc.). Not required by `WarpComputerUse`. |

## Interactive Architecture Explorer

Open [`architecture.html`](./architecture.html) directly in any browser (zero external CDN requests, works offline via `file://`) to explore:
- The live 36-crate layered dependency graph with upstream/downstream highlight on hover or click
- Runtime execution pipelines for all four library suites
- License boundary filtering (**MIT** vs **AGPL-3.0-only**) and one-click links to every crate's `README.md` / `README.zh.md`

## License Boundaries

- **`WarpUI/`** (`warpui_core`, `warpui`, `warpui_examples`) is licensed under **MIT** ([`LICENSE-MIT`](./LICENSE-MIT)).
- **`WarpComputerUse/`**, **`WarpEditor/`**, **`WarpTerminal/`**, and **`shared/`** are licensed under **AGPL-3.0-only** ([`LICENSE-AGPL`](./LICENSE-AGPL)), matching upstream `warpdotdev/warp`.

## Prerequisites & Quick Start (macOS)

- Rust toolchain pinned in [`rust-toolchain.toml`](./rust-toolchain.toml) (`1.100.1` via `rustup`).
- Xcode + Apple `MetalToolchain` (required to compile `WarpUI` Metal shaders).

```bash
export PATH="$HOME/.cargo/bin:$PATH"
export SDKROOT=/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk

# Build all 4 showcase binaries
cargo build -p warp_computer_use_examples -p warpui_examples -p warp_editor_examples -p warp_terminal_examples

# Run each showcase
cargo run -p warp_computer_use_examples -- inspect
cargo run -p warpui_examples                    # or add: -- --smoke
cargo run -p warp_editor_examples -- demo
cargo run -p warp_terminal_examples -- demo
```

## Complete Package Index (All 36 Cargo Packages)

| Package | Path | License | Internal Deps | Used By |
| --- | --- | --- | ---: | ---: |
| [`computer_use`](./WarpComputerUse/computer_use/README.md) ([中文](./WarpComputerUse/computer_use/README.zh.md)) | `WarpComputerUse/computer_use` | `AGPL-3.0-only` | 0 | 2 |
| [`computer_use_mcp`](./WarpComputerUse/computer_use_mcp/README.md) ([中文](./WarpComputerUse/computer_use_mcp/README.zh.md)) | `WarpComputerUse/computer_use_mcp` | `AGPL-3.0-only` | 1 | 1 |
| [`warp_computer_use_examples`](./WarpComputerUse/examples/README.md) ([中文](./WarpComputerUse/examples/README.zh.md)) | `WarpComputerUse/examples` | `AGPL-3.0-only` | 2 | 0 |
| [`warp_editor`](./WarpEditor/editor/README.md) ([中文](./WarpEditor/editor/README.zh.md)) | `WarpEditor/editor` | `AGPL-3.0-only` | 11 | 1 |
| [`warp_editor_examples`](./WarpEditor/examples/README.md) ([中文](./WarpEditor/examples/README.zh.md)) | `WarpEditor/examples` | `AGPL-3.0-only` | 7 | 0 |
| [`vim`](./WarpEditor/vim/README.md) ([中文](./WarpEditor/vim/README.zh.md)) | `WarpEditor/vim` | `AGPL-3.0-only` | 3 | 2 |
| [`warp_terminal_examples`](./WarpTerminal/examples/README.md) ([中文](./WarpTerminal/examples/README.zh.md)) | `WarpTerminal/examples` | `AGPL-3.0-only` | 6 | 0 |
| [`secret_redaction`](./WarpTerminal/secret_redaction/README.md) ([中文](./WarpTerminal/secret_redaction/README.zh.md)) | `WarpTerminal/secret_redaction` | `AGPL-3.0-only` | 4 | 2 |
| [`warp_completer`](./WarpTerminal/warp_completer/README.md) ([中文](./WarpTerminal/warp_completer/README.zh.md)) | `WarpTerminal/warp_completer` | `AGPL-3.0-only` | 8 | 2 |
| [`warp_terminal`](./WarpTerminal/warp_terminal/README.md) ([中文](./WarpTerminal/warp_terminal/README.zh.md)) | `WarpTerminal/warp_terminal` | `AGPL-3.0-only` | 14 | 1 |
| [`warpui_examples`](./WarpUI/examples/README.md) ([中文](./WarpUI/examples/README.zh.md)) | `WarpUI/examples` | `MIT` | 1 | 0 |
| [`warpui`](./WarpUI/warpui/README.md) ([中文](./WarpUI/warpui/README.zh.md)) | `WarpUI/warpui` | `MIT` | 5 | 2 |
| [`warpui_core`](./WarpUI/warpui_core/README.md) ([中文](./WarpUI/warpui_core/README.zh.md)) | `WarpUI/warpui_core` | `MIT` | 6 | 11 |
| [`asset_cache`](./shared/asset_cache/README.md) ([中文](./shared/asset_cache/README.zh.md)) | `shared/asset_cache` | `AGPL-3.0-only` | 2 | 1 |
| [`channel_versions`](./shared/channel_versions/README.md) ([中文](./shared/channel_versions/README.zh.md)) | `shared/channel_versions` | `AGPL-3.0-only` | 0 | 1 |
| [`command`](./shared/command/README.md) ([中文](./shared/command/README.zh.md)) | `shared/command` | `AGPL-3.0-only` | 1 | 6 |
| [`fuzzy_match`](./shared/fuzzy_match/README.md) ([中文](./shared/fuzzy_match/README.zh.md)) | `shared/fuzzy_match` | `AGPL-3.0-only` | 0 | 1 |
| [`ipynb_parser`](./shared/ipynb_parser/README.md) ([中文](./shared/ipynb_parser/README.zh.md)) | `shared/ipynb_parser` | `AGPL-3.0-only` | 1 | 1 |
| [`warp_isolation_platform`](./shared/isolation_platform/README.md) ([中文](./shared/isolation_platform/README.zh.md)) | `shared/isolation_platform` | `AGPL-3.0-only` | 2 | 1 |
| [`local_control`](./shared/local_control/README.md) ([中文](./shared/local_control/README.zh.md)) | `shared/local_control` | `AGPL-3.0-only` | 1 | 1 |
| [`markdown_parser`](./shared/markdown_parser/README.md) ([中文](./shared/markdown_parser/README.zh.md)) | `shared/markdown_parser` | `AGPL-3.0-only` | 0 | 5 |
| [`regex_dfas`](./shared/regex_dfas/README.md) ([中文](./shared/regex_dfas/README.zh.md)) | `shared/regex_dfas` | `AGPL-3.0-only` | 0 | 3 |
| [`settings`](./shared/settings/README.md) ([中文](./shared/settings/README.zh.md)) | `shared/settings` | `AGPL-3.0-only` | 5 | 1 |
| [`settings_value`](./shared/settings_value/README.md) ([中文](./shared/settings_value/README.zh.md)) | `shared/settings_value` | `AGPL-3.0-only` | 1 | 3 |
| [`settings_value_derive`](./shared/settings_value_derive/README.md) ([中文](./shared/settings_value_derive/README.zh.md)) | `shared/settings_value_derive` | `AGPL-3.0-only` | 0 | 1 |
| [`string-offset`](./shared/string-offset/README.md) ([中文](./shared/string-offset/README.zh.md)) | `shared/string-offset` | `AGPL-3.0-only` | 0 | 8 |
| [`sum_tree`](./shared/sum_tree/README.md) ([中文](./shared/sum_tree/README.zh.md)) | `shared/sum_tree` | `AGPL-3.0-only` | 1 | 3 |
| [`virtual-fs`](./shared/virtual_fs/README.md) ([中文](./shared/virtual_fs/README.zh.md)) | `shared/virtual_fs` | `AGPL-3.0-only` | 0 | 0 |
| [`warp_assets`](./shared/warp_assets/README.md) ([中文](./shared/warp_assets/README.zh.md)) | `shared/warp_assets` | `AGPL-3.0-only` | 1 | 1 |
| [`warp_cli`](./shared/warp_cli/README.md) ([中文](./shared/warp_cli/README.zh.md)) | `shared/warp_cli` | `AGPL-3.0-only` | 4 | 2 |
| [`warp_core`](./shared/warp_core/README.md) ([中文](./shared/warp_core/README.zh.md)) | `shared/warp_core` | `AGPL-3.0-only` | 9 | 7 |
| [`warp_errors`](./shared/warp_errors/README.md) ([中文](./shared/warp_errors/README.zh.md)) | `shared/warp_errors` | `AGPL-3.0-only` | 1 | 12 |
| [`warp_features`](./shared/warp_features/README.md) ([中文](./shared/warp_features/README.zh.md)) | `shared/warp_features` | `AGPL-3.0-only` | 0 | 8 |
| [`warp_util`](./shared/warp_util/README.md) ([中文](./shared/warp_util/README.zh.md)) | `shared/warp_util` | `AGPL-3.0-only` | 2 | 7 |
| [`warpui_extras`](./shared/warpui_extras/README.md) ([中文](./shared/warpui_extras/README.zh.md)) | `shared/warpui_extras` | `AGPL-3.0-only` | 2 | 2 |
| [`websocket`](./shared/websocket/README.md) ([中文](./shared/websocket/README.zh.md)) | `shared/websocket` | `AGPL-3.0-only` | 0 | 2 |

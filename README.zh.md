# warp-lib

> [English](./README.md) · [**交互式架构与运行关系图（`architecture.html`）**](./architecture.html)

从 [warpdotdev/warp](https://github.com/warpdotdev/warp) 抽离并重构而成的独立可复用 Rust 基础库工作区，按四大核心库目录组织，配套 4 个高复杂度可编译运行示例，以及全部 36 个 Cargo 包的中英双语详尽文档。

## 四大顶层库套件

| 目录套件 | 包含的 Cargo 包 | 开源协议 | 可运行示例 | 核心定位 |
| --- | --- | --- | --- | --- |
| **WarpComputerUse** | [`computer_use`](./WarpComputerUse/computer_use/README.zh.md)、[`computer_use_mcp`](./WarpComputerUse/computer_use_mcp/README.zh.md) | AGPL-3.0-only | [`computer_use_studio`](./WarpComputerUse/examples/README.zh.md) | **零 `shared/` 内部依赖。** 跨平台桌面/后台单窗口截屏、键鼠合成、Anthropic/OpenAI 视觉坐标缩放与标准 MCP stdio 服务端。 |
| **WarpUI** | [`warpui_core`](./WarpUI/warpui_core/README.zh.md)、[`warpui`](./WarpUI/warpui/README.zh.md) | **MIT** | [`warpui_workbench`](./WarpUI/examples/README.zh.md) | 原生 Metal / wgpu GPU 加速桌面 UI 框架，内置 Entity-Model-Handle 响应式对象图、类 Flutter 布局、TUI 字符网格与无窗口运行时。 |
| **WarpEditor** | [`warp_editor`](./WarpEditor/editor/README.zh.md)、[`vim`](./WarpEditor/vim/README.zh.md) | AGPL-3.0-only | [`editor_engine_lab`](./WarpEditor/examples/README.zh.md) | 基于 `SumTree` B-tree Rope 的富文本/Markdown 编辑器引擎，具备免拷贝 lazy-DFA 正则检索、多光标锚点、Histogram 增量 diff、Undo/Redo 与 Vim 状态机。 |
| **WarpTerminal** | [`warp_terminal`](./WarpTerminal/warp_terminal/README.zh.md)、[`warp_completer`](./WarpTerminal/warp_completer/README.zh.md)、[`secret_redaction`](./WarpTerminal/secret_redaction/README.zh.md) | AGPL-3.0-only | [`block_terminal_runner`](./WarpTerminal/examples/README.zh.md) | Block 化 VT100/TrueColor/OSC-8 终端仿真器（`BlockGrid`）、跨平台 PTY 运行时、网格级实时密钥脱敏与内置 400+ 命令规格的语义补全引擎。 |
| **公共底座（shared）** | `shared/` 下 23 个最小公共 crate | AGPL-3.0-only | — | 为 UI / Editor / Terminal 提供数据结构、解析器、配置与平台抽象（`WarpComputerUse` 完全不依赖此目录）。 |

## 交互式架构与运行关系图

用浏览器直接打开根目录的 [`architecture.html`](./architecture.html)（纯离线单文件，无外部 CDN 依赖）：
- 交互式查看 36 个 Cargo 包的分层依赖网络，悬停或点击任意节点高亮上下游调用关系
- 查看四大库套件的端到端**运行时数据流与控制流管线**
- 按协议（**MIT** / **AGPL-3.0-only**）、层级或关键词实时筛选并直达每个包的 `README.md` / `README.zh.md`

## 许可证边界说明

- **`WarpUI/`**（`warpui_core`、`warpui`、`warpui_examples`）采用 **MIT** 协议（[`LICENSE-MIT`](./LICENSE-MIT)）。
- **`WarpComputerUse/`**、**`WarpEditor/`**、**`WarpTerminal/`** 及 **`shared/`** 采用 **AGPL-3.0-only** 协议（[`LICENSE-AGPL`](./LICENSE-AGPL)），与上游 `warpdotdev/warp` 保持一致。

## 环境要求与快速运行（macOS）

- Rust 工具链版本已固定于 [`rust-toolchain.toml`](./rust-toolchain.toml)（`1.100.1`，由 `rustup` 管理）。
- 编译 `WarpUI` 原生 Metal 着色器需安装 Xcode 与 Apple `MetalToolchain`。

```bash
export PATH="$HOME/.cargo/bin:$PATH"
export SDKROOT=/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk

# 一次性构建 4 个综合示例二进制
cargo build -p warp_computer_use_examples -p warpui_examples -p warp_editor_examples -p warp_terminal_examples

# 分别运行示例
cargo run -p warp_computer_use_examples -- inspect
cargo run -p warpui_examples                    # 或无头冒烟模式：-- --smoke
cargo run -p warp_editor_examples -- demo
cargo run -p warp_terminal_examples -- demo
```

## 全部 36 个 Cargo 包文档索引

| Cargo 包 | 路径 | 协议 | 内部依赖数 | 被依赖数 |
| --- | --- | --- | ---: | ---: |
| [`computer_use`](./WarpComputerUse/computer_use/README.zh.md) ([EN](./WarpComputerUse/computer_use/README.md)) | `WarpComputerUse/computer_use` | `AGPL-3.0-only` | 0 | 2 |
| [`computer_use_mcp`](./WarpComputerUse/computer_use_mcp/README.zh.md) ([EN](./WarpComputerUse/computer_use_mcp/README.md)) | `WarpComputerUse/computer_use_mcp` | `AGPL-3.0-only` | 1 | 1 |
| [`warp_computer_use_examples`](./WarpComputerUse/examples/README.zh.md) ([EN](./WarpComputerUse/examples/README.md)) | `WarpComputerUse/examples` | `AGPL-3.0-only` | 2 | 0 |
| [`warp_editor`](./WarpEditor/editor/README.zh.md) ([EN](./WarpEditor/editor/README.md)) | `WarpEditor/editor` | `AGPL-3.0-only` | 11 | 1 |
| [`warp_editor_examples`](./WarpEditor/examples/README.zh.md) ([EN](./WarpEditor/examples/README.md)) | `WarpEditor/examples` | `AGPL-3.0-only` | 7 | 0 |
| [`vim`](./WarpEditor/vim/README.zh.md) ([EN](./WarpEditor/vim/README.md)) | `WarpEditor/vim` | `AGPL-3.0-only` | 3 | 2 |
| [`warp_terminal_examples`](./WarpTerminal/examples/README.zh.md) ([EN](./WarpTerminal/examples/README.md)) | `WarpTerminal/examples` | `AGPL-3.0-only` | 6 | 0 |
| [`secret_redaction`](./WarpTerminal/secret_redaction/README.zh.md) ([EN](./WarpTerminal/secret_redaction/README.md)) | `WarpTerminal/secret_redaction` | `AGPL-3.0-only` | 4 | 2 |
| [`warp_completer`](./WarpTerminal/warp_completer/README.zh.md) ([EN](./WarpTerminal/warp_completer/README.md)) | `WarpTerminal/warp_completer` | `AGPL-3.0-only` | 8 | 2 |
| [`warp_terminal`](./WarpTerminal/warp_terminal/README.zh.md) ([EN](./WarpTerminal/warp_terminal/README.md)) | `WarpTerminal/warp_terminal` | `AGPL-3.0-only` | 14 | 1 |
| [`warpui_examples`](./WarpUI/examples/README.zh.md) ([EN](./WarpUI/examples/README.md)) | `WarpUI/examples` | `MIT` | 1 | 0 |
| [`warpui`](./WarpUI/warpui/README.zh.md) ([EN](./WarpUI/warpui/README.md)) | `WarpUI/warpui` | `MIT` | 5 | 2 |
| [`warpui_core`](./WarpUI/warpui_core/README.zh.md) ([EN](./WarpUI/warpui_core/README.md)) | `WarpUI/warpui_core` | `MIT` | 6 | 11 |
| [`asset_cache`](./shared/asset_cache/README.zh.md) ([EN](./shared/asset_cache/README.md)) | `shared/asset_cache` | `AGPL-3.0-only` | 2 | 1 |
| [`channel_versions`](./shared/channel_versions/README.zh.md) ([EN](./shared/channel_versions/README.md)) | `shared/channel_versions` | `AGPL-3.0-only` | 0 | 1 |
| [`command`](./shared/command/README.zh.md) ([EN](./shared/command/README.md)) | `shared/command` | `AGPL-3.0-only` | 1 | 6 |
| [`fuzzy_match`](./shared/fuzzy_match/README.zh.md) ([EN](./shared/fuzzy_match/README.md)) | `shared/fuzzy_match` | `AGPL-3.0-only` | 0 | 1 |
| [`ipynb_parser`](./shared/ipynb_parser/README.zh.md) ([EN](./shared/ipynb_parser/README.md)) | `shared/ipynb_parser` | `AGPL-3.0-only` | 1 | 1 |
| [`warp_isolation_platform`](./shared/isolation_platform/README.zh.md) ([EN](./shared/isolation_platform/README.md)) | `shared/isolation_platform` | `AGPL-3.0-only` | 2 | 1 |
| [`local_control`](./shared/local_control/README.zh.md) ([EN](./shared/local_control/README.md)) | `shared/local_control` | `AGPL-3.0-only` | 1 | 1 |
| [`markdown_parser`](./shared/markdown_parser/README.zh.md) ([EN](./shared/markdown_parser/README.md)) | `shared/markdown_parser` | `AGPL-3.0-only` | 0 | 5 |
| [`regex_dfas`](./shared/regex_dfas/README.zh.md) ([EN](./shared/regex_dfas/README.md)) | `shared/regex_dfas` | `AGPL-3.0-only` | 0 | 3 |
| [`settings`](./shared/settings/README.zh.md) ([EN](./shared/settings/README.md)) | `shared/settings` | `AGPL-3.0-only` | 5 | 1 |
| [`settings_value`](./shared/settings_value/README.zh.md) ([EN](./shared/settings_value/README.md)) | `shared/settings_value` | `AGPL-3.0-only` | 1 | 3 |
| [`settings_value_derive`](./shared/settings_value_derive/README.zh.md) ([EN](./shared/settings_value_derive/README.md)) | `shared/settings_value_derive` | `AGPL-3.0-only` | 0 | 1 |
| [`string-offset`](./shared/string-offset/README.zh.md) ([EN](./shared/string-offset/README.md)) | `shared/string-offset` | `AGPL-3.0-only` | 0 | 8 |
| [`sum_tree`](./shared/sum_tree/README.zh.md) ([EN](./shared/sum_tree/README.md)) | `shared/sum_tree` | `AGPL-3.0-only` | 1 | 3 |
| [`virtual-fs`](./shared/virtual_fs/README.zh.md) ([EN](./shared/virtual_fs/README.md)) | `shared/virtual_fs` | `AGPL-3.0-only` | 0 | 0 |
| [`warp_assets`](./shared/warp_assets/README.zh.md) ([EN](./shared/warp_assets/README.md)) | `shared/warp_assets` | `AGPL-3.0-only` | 1 | 1 |
| [`warp_cli`](./shared/warp_cli/README.zh.md) ([EN](./shared/warp_cli/README.md)) | `shared/warp_cli` | `AGPL-3.0-only` | 4 | 2 |
| [`warp_core`](./shared/warp_core/README.zh.md) ([EN](./shared/warp_core/README.md)) | `shared/warp_core` | `AGPL-3.0-only` | 9 | 7 |
| [`warp_errors`](./shared/warp_errors/README.zh.md) ([EN](./shared/warp_errors/README.md)) | `shared/warp_errors` | `AGPL-3.0-only` | 1 | 12 |
| [`warp_features`](./shared/warp_features/README.zh.md) ([EN](./shared/warp_features/README.md)) | `shared/warp_features` | `AGPL-3.0-only` | 0 | 8 |
| [`warp_util`](./shared/warp_util/README.zh.md) ([EN](./shared/warp_util/README.md)) | `shared/warp_util` | `AGPL-3.0-only` | 2 | 7 |
| [`warpui_extras`](./shared/warpui_extras/README.zh.md) ([EN](./shared/warpui_extras/README.md)) | `shared/warpui_extras` | `AGPL-3.0-only` | 2 | 2 |
| [`websocket`](./shared/websocket/README.zh.md) ([EN](./shared/websocket/README.md)) | `shared/websocket` | `AGPL-3.0-only` | 0 | 2 |

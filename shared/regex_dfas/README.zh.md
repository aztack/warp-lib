# `regex_dfas`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**双向（正向/反向）lazy-DFA 正则匹配引擎，内置线程安全状态池，专用于非连续缓冲区与终端网格的逐字节流式检索。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `regex_dfas`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/regex_dfas` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `regex_dfas` (lib) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`regex_dfas` 对 `regex_automata::hybrid::dfa::DFA` 进行了轻量化封装，将正向与反向 lazy-DFA 及线程安全的 `Pool<Cache>` 组合在一起。它让 `warp_terminal::BlockGrid` 与 `secret_redaction` 无需把网格复制成连续字符串，即可逐字节、双向执行高效正则匹配。

## 核心导出

- **`FindConfig`**：配置是否启用正则模式（`is_regex_enabled`）及大小写敏感（`is_case_sensitive`）。
- **`RegexDFAs`**：
  - `RegexDFAs::new(pattern)` / `new_with_config`：单模式构造。
  - `RegexDFAs::new_many`：将多条敏感信息或检索规则合并编译为一个联合 DFA。

## 使用示例

```rust
use regex_dfas::{FindConfig, RegexDFAs};

let dfas = RegexDFAs::new_with_config(
    r"ERR-\d{4}",
    FindConfig { is_regex_enabled: true, is_case_sensitive: true },
).expect("valid pattern");
```

## 构建与测试

```bash
cargo test -p regex_dfas
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

- [`secret_redaction`](../../WarpTerminal/secret_redaction/README.zh.md)（`WarpTerminal/secret_redaction`）
- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warp_terminal_examples`](../../WarpTerminal/examples/README.zh.md)（`WarpTerminal/examples`）

### 主要第三方依赖

`regex`、`regex-automata`

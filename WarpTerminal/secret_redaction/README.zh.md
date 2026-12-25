# `secret_redaction`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**高性能多规则敏感信息识别与脱敏库，支持企业级/用户级规则优先级合并，并同时提供字符串正则与终端网格流式 DFA 双引擎。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `secret_redaction`（`v0.0.0`，Rust 2024） |
| 目录路径 | `WarpTerminal/secret_redaction` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `secret_redaction` (lib) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`secret_redaction` 用于在普通文本以及 `warp_terminal::BlockGrid` 终端字符网格中实时发现并打码敏感凭据（云厂商 Key、API Token、Bearer 鉴权头、自定义企业内部令牌等）。

## 核心机制

- **双引擎一次性编译（`SecretsRegex`）**：
  - 规则更新时同时编译一份 `regex_automata::meta::Regex`（用于普通字符串扫描）与一份 `regex_dfas::RegexDFAs`（供 `warp_terminal` 按字节流式扫描非连续终端单元格）。
  - 通过全局 `Mutex<Arc<SecretsRegex>>`（`SECRETS_REGEX`）发布，读路径仅 O(1) 克隆 `Arc`，不阻塞并发渲染或解析。
- **企业级 vs 用户级优先级（`SecretLevel`）**：
  - `set_user_and_enterprise_secret_regexes` 将企业级规则排在前面并自动对用户级重复规则去重。
  - 重叠区间经 `merge_sorted_ranges_with_levels` 合并，始终保留更高优先级的 `SecretLevel::Enterprise` 归类。
- **内置规则库（`regexes` 模块）**：自带常见云服务与凭据格式的默认正则表达式集合。

## 核心导出 API

| 函数 / 类型 | 用途说明 |
| --- | --- |
| `set_user_and_enterprise_secret_regexes` | 编译并原子更新用户级与企业级敏感信息正则集合 |
| `find_secrets_in_text` | 返回排序合并后的敏感区间列表 `Vec<StringRange>` |
| `find_secrets_in_text_with_levels` | 返回带 `SecretLevel` 分级信息的命中列表 |
| `redact_secrets(&mut String)` | 原地将敏感字符替换为 `*`（`SECRET_REDACTION_REPLACEMENT_CHARACTER`） |
| `SECRETS_REGEX` | 供 `warp_terminal` 网格扫描器直接复用的共享句柄 |

## 使用示例

```rust
use regex::Regex;
use secret_redaction::{
    find_secrets_in_text_with_levels, redact_secrets, set_user_and_enterprise_secret_regexes,
};

let user = [Regex::new(r"AKIA[0-9A-Z]{16}").unwrap()];
let enterprise = [Regex::new(r"ENT_TOKEN_[A-Z0-9]{12}").unwrap()];
set_user_and_enterprise_secret_regexes(&user, &enterprise);

let mut line = "key=AKIAIOSFODNN7EXAMPLE corp=ENT_TOKEN_A1B2C3D4E5F6".to_string();
let hits = find_secrets_in_text_with_levels(&line);
println!("命中 {} 处敏感信息: {hits:?}", hits.len());
redact_secrets(&mut line);
assert!(!line.contains("AKIAIOSFODNN7EXAMPLE"));
```

## 构建与测试

```bash
cargo build -p secret_redaction
cargo test -p secret_redaction
```

## 工作区包依赖关系

### 依赖的内部工作区包

- [`regex_dfas`](../../shared/regex_dfas/README.zh.md)（`shared/regex_dfas`，AGPL-3.0-only）
- [`string-offset`](../../shared/string-offset/README.zh.md)（`shared/string-offset`，AGPL-3.0-only）
- [`warp_core`](../../shared/warp_core/README.zh.md)（`shared/warp_core`，AGPL-3.0-only）
- [`warp_errors`](../../shared/warp_errors/README.zh.md)（`shared/warp_errors`，AGPL-3.0-only）

### 被以下包依赖

- [`warp_terminal`](../warp_terminal/README.zh.md)（`WarpTerminal/warp_terminal`）
- [`warp_terminal_examples`](../examples/README.zh.md)（`WarpTerminal/examples`）

### 主要第三方依赖

`itertools`、`lazy_static`、`log`、`parking_lot`、`regex`、`regex-automata`

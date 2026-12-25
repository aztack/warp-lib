# `fuzzy_match`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**零内部依赖的模糊字符串匹配与通配符路径匹配库，返回得分与精确高亮字符下标。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `fuzzy_match`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/fuzzy_match` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `fuzzy_match` (lib) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`fuzzy_match` 基于 `fuzzy-matcher` 提供智能大小写模糊打分，并补充了针对文件路径检索优化的 glob 风格通配符匹配（`*` / `?`），主要为 `warp_completer` 提供候选项过滤与高亮下标。

## 核心导出

- **`FuzzyMatchResult`**：返回匹配得分与命中的字符下标列表（便于前端高亮匹配字母）。
- **模糊匹配**：`match_indices`（智能大小写）、`match_indices_case_insensitive`、`match_indices_case_insensitive_ignore_spaces`。
- **通配符匹配**：`contains_wildcards`、`match_wildcard_pattern`、`match_wildcard_pattern_case_insensitive`。

## 构建与测试

```bash
cargo test -p fuzzy_match
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

- [`warp_completer`](../../WarpTerminal/warp_completer/README.zh.md)（`WarpTerminal/warp_completer`）

### 主要第三方依赖

`fuzzy-matcher`

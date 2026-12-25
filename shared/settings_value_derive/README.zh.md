# `settings_value_derive`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**提供 #[derive(SettingsValue)] 过程宏，为配置文件枚举与结构体自动生成面向人类可读 TOML 的序列化代码。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `settings_value_derive`（`v0.0.0`，Rust 2024） |
| 目录路径 | `shared/settings_value_derive` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `settings_value_derive` (proc-macro) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`settings_value_derive` 是零内部依赖的过程宏（`proc-macro`）包，为自定义配置类型自动生成 `settings_value::SettingsValue` 实现：
- **枚举（Enum）**：自动将变体名转换为 `snake_case`，并对携带字段递归调用 `to_file_value` / `from_file_value`。
- **结构体（Struct）**：对每个字段递归生成面向用户 TOML 配置文件的友好键值表达。

## 使用示例

```rust
use settings_value::SettingsValue;

#[derive(SettingsValue, Clone, Debug, PartialEq)]
enum CursorShape {
    Block,
    VerticalBar,
    Underline,
}
```

## 构建与测试

```bash
cargo build -p settings_value_derive
cargo test -p settings_value --features derive
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

- [`settings_value`](../settings_value/README.zh.md)（`shared/settings_value`）

### 主要第三方依赖

`convert_case`、`proc-macro2`、`quote`、`syn`

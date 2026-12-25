# `virtual-fs`

> [English](./README.md) · [仓库总览](../../README.zh.md) · [交互式架构图](../../architecture.html)

**零内部依赖的轻量临时文件系统测试脚手架，用于构建隔离目录与模拟可执行文件夹具。**

| 属性 | 值 |
| --- | --- |
| Cargo 包名 | `virtual-fs`（`v0.1.0`，Rust 2024） |
| 目录路径 | `shared/virtual_fs` |
| 开源协议 | `AGPL-3.0-only` |
| 构建目标 | `virtual_fs` (lib) |
| Cargo Features | 无 |
| 源码规模 | 1 个 Rust 源文件 |

## 概述

`virtual-fs`（位于 `shared/virtual_fs`）基于 `tempfile::TempDir` 封装了自动清理的测试目录与文件夹具构造器，主要作为 `warpui` 在 Linux/FreeBSD 下的测试依赖（dev-dependency）。

## 核心导出

- **`VirtualFS`**：通过 `VirtualFS::test(tag, |dirs, fs| ...)` 创建作用域隔离的临时工作目录。
- **`Dirs`**：暴露规范化后的根目录与测试路径。
- **`Stub`**：声明式生成含内容文件、空文件或 Unix 模拟可执行文件（`MockExecutable`）。

## 构建与测试

```bash
cargo test -p virtual-fs
```

## 工作区包依赖关系

### 依赖的内部工作区包

无 —— 叶子级公共基础包，**零内部工作区依赖**，可单独抽离复用。

### 被以下包依赖

主要供平台条件编译或测试（dev-dependencies）使用。

### 主要第三方依赖

`dunce`、`getset`、`tempfile`

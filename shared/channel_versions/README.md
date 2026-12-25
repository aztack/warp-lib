# `channel_versions`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Zero-internal-dependency Warp release channel version parser, comparator, override applier, and changelog serializer.**

| Property | Value |
| --- | --- |
| Package | `channel_versions` (`v0.1.0`, Rust 2024) |
| Path | `shared/channel_versions` |
| License | `AGPL-3.0-only` |
| Targets | `channel_versions` (lib), `apply_overrides` (bin), `version_compare` (bin) |
| Cargo Features | `cli`, `default` |
| Source Files | 4 Rust files |

## Overview

`channel_versions` models Warp's `dev` / `preview` / `stable` release channel manifests, parses date-stamped version strings (`v0.YYYY.MM.DD.HH.MM.stable_NN` with memoized caching), compares versions, applies channel overrides, and serializes structured Markdown changelogs.

It also provides two CLI utilities behind the default `cli` feature: `apply_overrides` and `version_compare`.

## Key Exports

- **`ChannelVersions`**, **`ChannelVersion`**, **`VersionInfo`**, **`ParsedVersion`**: Serde manifest types and cached version parser.
- **`ChannelChangelogs`**, **`Changelog`**, **`Section`**, **`MarkdownSection`**: Release-note structure.
- **`overrides`**: Override rules for pinning or rolling back channel releases.

## Build & Test

```bash
cargo test -p channel_versions
```

## Workspace Relationships

### Internal Workspace Dependencies

None — leaf foundation crate with **zero internal workspace dependencies**.

### Used By

- [`warp_terminal`](../../WarpTerminal/warp_terminal/README.md) (`WarpTerminal/warp_terminal`)

### Notable External Crates

`anyhow`, `chrono`, `clap`, `lazy_static`, `memo-map`, `regex`, `serde`, `serde_json`

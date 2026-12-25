# `asset_cache`

> [中文文档](./README.zh.md) · [Repository Overview](../../README.md) · [Interactive Architecture Map](../../architecture.html)

**Async HTTP URL and base64 data-URI asset loaders (with optional disk persistence) extending warpui_core::AssetCache.**

| Property | Value |
| --- | --- |
| Package | `asset_cache` (`v0.0.0`, Rust 2024) |
| Path | `shared/asset_cache` |
| License | `AGPL-3.0-only` |
| Targets | `asset_cache` (lib) |
| Cargo Features | None |
| Source Files | 1 Rust files |

## Overview

`asset_cache` bridges `warpui_core::assets::asset_cache::AssetCache` with network fetching (`reqwest`), inline `data:` URI decoding (capped at `MAX_DATA_URI_PAYLOAD_BYTES = 16 MiB`), and optional local disk caching (`async-fs`). Primarily used by `warp_editor` for rendering Markdown and notebook images.

## Key Exports

- **`url_source(url)`**: Async in-memory HTTP fetcher (`UrlAssetWithoutPersistence`).
- **`url_source_with_persistence(url, dir)`**: Async HTTP fetcher with disk cache (`UrlAssetWithPersistence`).
- **`data_uri_source(uri)`** & **`data_uri_exceeds_limit`**: Safe base64 `data:` URI decoder (`DataUriAsset`).
- **`AssetCacheExt`**: Convenience extension methods on `warpui_core::AssetCache`.

## Build & Test

```bash
cargo test -p asset_cache
```

## Workspace Relationships

### Internal Workspace Dependencies

- [`warp_errors`](../warp_errors/README.md) (`shared/warp_errors`, AGPL-3.0-only)
- [`warpui_core`](../../WarpUI/warpui_core/README.md) (`WarpUI/warpui_core`, MIT)

### Used By

- [`warp_editor`](../../WarpEditor/editor/README.md) (`WarpEditor/editor`)

### Notable External Crates

`anyhow`, `async-compat`, `async-fs`, `base64`, `bytes`, `cfg-if`, `futures`, `log`, `reqwest`, `url`

# hugeicons-gpui

[简体中文](README.zh-CN.md) · [Browse icons](https://nedroe.github.io/hugeicons-gpui/) · [crates.io](https://crates.io/crates/hugeicons-gpui) · [docs.rs](https://docs.rs/hugeicons-gpui)

Use [Hugeicons](https://github.com/hugeicons/hugeicons) SVGs as typed Rust elements in GPUI and GPUI Fast. Find an icon in the gallery, copy a name such as `IconName::Search`, and use it in your view. Load the full catalog while prototyping or embed just the icons your app ships.

## Browse the icons

**[Open the web gallery](https://nedroe.github.io/hugeicons-gpui/)** to search by Rust name or SVG filename, preview icons at 16, 24, 32, or 48 px, and copy the selected Rust name. No Rust installation is needed for the web gallery.

The repository also includes native examples. Run these from a checkout with the stable Rust toolchain:

| Example | Command | What it shows |
| --- | --- | --- |
| Icon gallery | `cargo run --locked --example preview` | Search, keyboard navigation, and copyable Rust names |
| Selected icons | `cargo run --locked --example basic` | A small asset bundle, raw SVG bytes, and icon styling |
| GPUI Fast toolbar | `cargo run --locked --example gpui_kit --no-default-features --features gpui-fast,bundled` | Using icon and application assets together |

The examples enable `font-kit` on macOS and X11 on Linux. If Xcode reports that the Metal compiler is missing, run `xcodebuild -downloadComponent MetalToolchain`.

## Quick start: GPUI

Add these dependencies to your application's `Cargo.toml`:

```toml
[dependencies]
hugeicons-gpui = "0.0.1"
gpui = { version = "=0.3.0", default-features = false }
gpui_platform = { version = "=0.3.0", features = ["font-kit", "x11"] }
```

Register the asset source on the application builder before opening any windows:

```rust
use hugeicons_gpui::HugeiconsAssets;

let app = gpui_platform::application().with_assets(HugeiconsAssets);
```

Then use an `IconName` in a view. It inherits the surrounding text size and color; use `Icon` when you want to set them explicitly.

```rust
use gpui::{IntoElement, ParentElement, Styled, div, px};
use hugeicons_gpui::{Icon, IconName};

fn toolbar() -> impl IntoElement {
    div()
        .flex()
        .gap_3()
        .child(IconName::Home)
        .child(Icon::new(IconName::Search).with_size(px(20.)))
}
```

## Choose an asset source

- **Full catalog:** register `HugeiconsAssets` on native targets. Debug builds read the SVGs from disk; release builds embed them.
- **Existing app assets:** register `HugeiconsAssets.with_fallback(app_assets)`. The icon source handles matching paths first.
- **Selected icons:** use `icon_assets!` to embed only the icons you list. The generated source returns `Ok(None)` for other paths.
- **Raw SVG bytes:** with `bundled` enabled, `Icon::new(IconName::Star).data(embedded::Star.1)` bypasses asset lookup. Import `hugeicons_gpui::embedded` to access the bytes.

For example, replace the full catalog with three toolbar icons:

```rust
use hugeicons_gpui::icon_assets;

icon_assets!(pub ToolbarAssets, [Home, Search, Heart]);
let app = gpui_platform::application().with_assets(ToolbarAssets);
```

## GPUI Fast and Cargo features

Choose one backend per build. For GPUI Fast, disable the default features and use the matching platform crate:

```toml
[dependencies]
hugeicons-gpui = { version = "0.0.1", default-features = false, features = ["gpui-fast", "bundled"] }
gpui = { package = "gpui-fast", version = "=0.1.23", default-features = false }
gpui_platform = { package = "gpui-fast-platform", version = "=0.1.23", features = ["font-kit", "x11"] }
```

| Feature | Default | What it enables |
| --- | --- | --- |
| `gpui` | Yes | Elements for standard GPUI |
| `gpui-fast` | No | Elements for GPUI Fast |
| `bundled` | Yes | Embedded SVG constants, subset embedding with a backend, and the full native asset source |

Without `bundled`, provide the paths returned by `IconName::path()` through your own asset source. With all features disabled, `IconName::ALL` and `IconName::path()` are still available.

## Catalog maintenance

Normal Cargo builds use the committed SVGs and indexes. They do not need Python or download icons from upstream. When storing an icon choice, keep its asset path rather than an enum ordinal. For example, `search-01.svg` maps to `Search` when `search.svg` is absent, and to `Search01` when both exist.

To maintain the catalog, run these commands from the repository root with Python 3.11+ and curl:

```sh
python3 scripts/sync.py --locked --check
python3 scripts/sync.py
```

The first command verifies the pinned catalog without writing files. The second refreshes the SVGs, indexes, license, and `upstream.json` from upstream `main`. Use `--rev <full-commit-SHA>` to select a specific upstream commit, and review any Rust name changes before releasing.

## License and credits

The Rust library and the upstream icons are MIT-licensed. See [LICENSE](LICENSE) and [LICENSE-Hugeicons.md](LICENSE-Hugeicons.md).

Thanks to [Hugeicons](https://github.com/hugeicons/hugeicons), [GPUI](https://github.com/zed-industries/gpui), and [GPUI Kit](https://github.com/longbridge/gpui-kit).

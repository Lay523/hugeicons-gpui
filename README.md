# hugeicons-gpui

[![Crates.io](https://img.shields.io/crates/v/hugeicons-gpui.svg)](https://crates.io/crates/hugeicons-gpui)
[![Documentation](https://docs.rs/hugeicons-gpui/badge.svg)](https://docs.rs/hugeicons-gpui)
[![License](https://img.shields.io/crates/l/hugeicons-gpui.svg)](LICENSE)

English | [简体中文](README.zh-CN.md)

[Hugeicons](https://github.com/hugeicons/hugeicons) for GPUI, GPUI Fast, and GPUI Kit.

A collection of 6,000+ SVG icons with type-safe identifiers, customizable styling, selective asset embedding, and GPUI Kit integration.

**[Browse Icons](https://nedroe.github.io/hugeicons-gpui/)** · [Documentation](https://docs.rs/hugeicons-gpui) · [Crates.io](https://crates.io/crates/hugeicons-gpui)

## Features

- 6,000+ SVG icons from the official Hugeicons repository.
- Type-safe icon names with IDE autocompletion.
- Support for GPUI and GPUI Fast.
- GPUI Kit integration through the `gpui_kit!` macro.
- Full and selective SVG asset embedding.
- Customizable size, color, and rotation.
- Direct rendering from SVG bytes.
- Asset source composition with fallback support.
- Offline icon generation during Cargo builds.

## Installation

### GPUI

```toml
[dependencies]
hugeicons-gpui = "0.0.1"
gpui = { version = "=0.3.0", default-features = false }
gpui_platform = { version = "=0.3.0", features = ["font-kit", "multithreaded", "x11"] }
```

### GPUI Fast

```toml
[dependencies]
hugeicons-gpui = { version = "0.0.1", default-features = false, features = ["gpui-fast", "bundled"] }
gpui = { package = "gpui-fast", version = "=0.1.23", default-features = false }
gpui_platform = { package = "gpui-fast-platform", version = "=0.1.23", features = ["font-kit", "multithreaded", "x11"] }
```

### GPUI Kit

```toml
[dependencies]
hugeicons-gpui = { version = "0.0.1", default-features = false, features = ["gpui-fast", "bundled"] }
gpui-kit = { version = "=1.0.0", default-features = false, features = ["gpui-fast", "component", "assets", "x11", "web-threads"] }
```

> [!IMPORTANT]
> Select one GPUI backend per application. When using GPUI Fast, disable the default features of `hugeicons-gpui` and enable `gpui-fast`.

## Quick Start

Register `HugeiconsAssets` before opening a window.

```rust
use hugeicons_gpui::HugeiconsAssets;

fn main() {
    gpui_platform::application()
        .with_assets(HugeiconsAssets)
        .run(|cx| {
            // Initialize your application.
        });
}
```

Use icons directly in your views.

```rust
use gpui::{prelude::*, *};
use hugeicons_gpui::{Icon, IconName};

fn toolbar() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(IconName::Home)
        .child(IconName::Search)
        .child(IconName::Settings)
        .child(
            Icon::new(IconName::Heart)
                .with_size(px(24.))
                .text_color(rgb(0xef4444)),
        )
}
```

## Usage

### IconName

Use `IconName` directly as a GPUI element. The icon inherits the surrounding text size and color.

```rust
div()
    .text_xl()
    .text_color(rgb(0x087965))
    .child(IconName::Home)
```

### Custom Size

```rust
use hugeicons_gpui::{Icon, IconName, Size};

Icon::new(IconName::Search)
    .with_size(px(32.))
```

You can also use predefined sizes.

```rust
Icon::new(IconName::Search)
    .with_size(Size::Large)
```

### Custom Color

```rust
Icon::new(IconName::Heart)
    .text_color(rgb(0xef4444))
```

### Rotation

```rust
Icon::new(IconName::Star)
    .rotate(radians(0.25))
```

### SVG Bytes

Render embedded SVG bytes directly without registering an asset source.

```rust
use hugeicons_gpui::{Icon, embedded};

Icon::from_data(embedded::Star.1)
    .with_size(px(32.))
    .rotate(radians(0.25))
```

### Asset Path

```rust
let path = IconName::Search.path();

assert_eq!(path, "hugeicons/search-01.svg");
```

### All Icons

```rust
for icon in IconName::ALL {
    println!("{icon:?}: {}", icon.path());
}
```

## Asset Management

### Full Catalog

Register the complete native icon catalog.

```rust
use hugeicons_gpui::HugeiconsAssets;

gpui_platform::application()
    .with_assets(HugeiconsAssets)
```

SVG files are loaded from disk in debug builds and embedded in release builds.

### Selective Embedding

Use `icon_assets!` to create an asset source containing only the icons required by your application.

```rust
use hugeicons_gpui::icon_assets;

icon_assets!(pub AppAssets, [
    Home,
    Search,
    Heart,
    Settings,
]);
```

Register the generated asset source.

```rust
gpui_platform::application()
    .with_assets(AppAssets)
```

This is useful for applications that only need a small subset of the catalog.

### Multiple Asset Sources

Combine Hugeicons with an existing application asset source.

```rust
use hugeicons_gpui::HugeiconsAssets;

gpui_platform::application()
    .with_assets(HugeiconsAssets.with_fallback(AppAssets))
```

Hugeicons handles matching icon paths first. Other requests are delegated to the fallback asset source.

## GPUI Kit Integration

The `gpui_kit!` macro generates a local icon adapter compatible with GPUI Kit's `IconNamed` and `IntoElement` traits.

GPUI Kit is only required by applications that invoke this macro.

### Full Catalog

```rust
hugeicons_gpui::gpui_kit!();
```

This generates a public `HugeIcon` type.

### Custom Type Name

```rust
hugeicons_gpui::gpui_kit!(pub MyIcon);
```

### Selected Icons

Generate associated constants only for the icons you need.

```rust
hugeicons_gpui::gpui_kit!(pub HugeIcon, [
    Home,
    Search,
    Heart,
    Settings,
]);
```

Selective adapter generation controls the available associated constants. Use `icon_assets!` separately to control SVG embedding.

### Register Assets

Register both Hugeicons and GPUI Kit's built-in assets.

```rust
use gpui_kit::assets::Assets;
use hugeicons_gpui::HugeiconsAssets;

fn main() {
    gpui_kit::application()
        .with_assets(HugeiconsAssets.with_fallback(Assets))
        .run(|cx| {
            gpui_kit::init(cx);

            // Open your application window.
        });
}
```

### Using GPUI Kit Components

```rust
use gpui_kit::{
    component::{Icon, IconName, button::*},
    prelude::*,
    *,
};

hugeicons_gpui::gpui_kit!();

fn toolbar() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Button::new("search")
                .icon(HugeIcon::Search)
                .label("Search"),
        )
        .child(
            Button::new("settings")
                .icon(HugeIcon::Settings)
                .label("Settings"),
        )
        .child(
            Button::new("confirm")
                .icon(IconName::Check)
                .label("Confirm"),
        )
        .child(Icon::new(HugeIcon::Heart))
        .child(HugeIcon::Home)
}
```

### Type Conversion

```rust
use hugeicons_gpui::IconName;

let icon: HugeIcon = IconName::Search.into();

let name: IconName = icon.into();
```

### Renamed Dependencies

If GPUI Kit is renamed in your application's `Cargo.toml`, provide its dependency name to the macro.

```rust
hugeicons_gpui::gpui_kit!(pub HugeIcon, kit);
```

You can also combine a renamed dependency with selective generation.

```rust
hugeicons_gpui::gpui_kit!(pub HugeIcon, kit, [
    Home,
    Search,
    Settings,
]);
```

## Cargo Features

| Feature | Default | Description |
| --- | :---: | --- |
| `gpui` | Yes | Standard GPUI integration |
| `gpui-fast` | No | GPUI Fast integration |
| `bundled` | Yes | Embedded SVG assets and asset source support |

### Catalog Only

Use the icon catalog without a GPUI backend or bundled SVG assets.

```toml
[dependencies]
hugeicons-gpui = { version = "0.0.1", default-features = false }
```

```rust
use hugeicons_gpui::IconName;

println!("{}", IconName::Search.path());
println!("{}", IconName::ALL.len());
```

## Examples

The examples are organized as an independent Cargo workspace. Each package manages its own platform dependencies, keeping the library independent of GPUI Kit and platform-specific example dependencies.

```text
examples/
├── Cargo.toml
├── Cargo.lock
├── test.sh
├── gpui/
│   ├── Cargo.toml
│   └── src/bin/
│       ├── basic.rs
│       └── preview.rs
├── gpui-fast/
│   ├── Cargo.toml
│   └── src/main.rs
└── gpui-kit/
    ├── Cargo.toml
    └── src/main.rs
```

Clone the repository and enter the examples workspace.

```bash
git clone https://github.com/NedRoe/hugeicons-gpui.git
cd hugeicons-gpui/examples
```

### GPUI Basic

Demonstrates selective embedding, icon styling, rotation, and raw SVG rendering.

```bash
cargo run --bin basic
```

### Icon Preview

Browse the entire icon catalog with search, size selection, keyboard navigation, and clipboard support.

```bash
cargo run --bin preview
```

### GPUI Fast

Demonstrates Hugeicons with the GPUI Fast backend.

```bash
cargo run -p demo-gpui-fast
```

### GPUI Kit

Compare GPUI Kit's built-in icons and Hugeicons side by side using GPUI Kit components.

```bash
cargo run -p demo-gpui-kit
```

### Testing

Run the example packages independently.

```bash
sh test.sh
```

Or test a specific package.

```bash
cargo test --locked -p demo-gpui
cargo test --locked -p demo-gpui-fast
cargo test --locked -p demo-gpui-kit
```

> [!WARNING]
> Avoid running `cargo build --workspace` or `cargo test --workspace` inside the examples workspace. Cargo may unify the GPUI and GPUI Fast features of the shared library dependency.

## Icon Naming

SVG filenames are converted into Rust identifiers during synchronization.

| SVG filename | Rust identifier |
| --- | --- |
| `home-01.svg` | `IconName::Home` |
| `search-01.svg` | `IconName::Search` |
| `search-02.svg` | `IconName::Search02` |
| `arrow-down.svg` | `IconName::ArrowDown` |
| `heart.svg` | `IconName::Heart` |

The naming rules include the following:

- Convert filenames to PascalCase.
- Convert leading digits into English words.
- Prefer filenames that do not begin with digits when names conflict.
- Remove the `01` suffix when the corresponding unnumbered icon is absent.
- Resolve remaining naming conflicts with suffixes such as `Alt2` and `Alt3`.

For example, when `search.svg` is absent:

```text
Search   = hugeicons/search-01.svg
Search02 = hugeicons/search-02.svg
```

When `search.svg` exists:

```text
Search   = hugeicons/search.svg
Search01 = hugeicons/search-01.svg
Search02 = hugeicons/search-02.svg
```

## Synchronizing Icons

Icons are synchronized from the official [Hugeicons repository](https://github.com/hugeicons/hugeicons/tree/main/icons).

Normal Cargo builds use the committed SVG files and indexes. Python and network access are only needed when synchronizing the upstream catalog.

### Requirements

- Python 3.11+
- Git
- curl

Run the following commands from the repository root.

### Update to the Latest Version

```bash
python3 scripts/sync.py
```

### Verify the Locked Version

```bash
python3 scripts/sync.py --locked --check
```

### Synchronize a Specific Commit

```bash
python3 scripts/sync.py --rev <commit-sha>
```

The synchronization script maintains the SVG files, generated indexes, upstream license, and `upstream.json`.

`build.rs` generates the Rust icon catalog from these local files.

## License

The library is distributed under the MIT License.

- [Library License](LICENSE)
- [Hugeicons License](LICENSE-Hugeicons.md)

## Acknowledgements

Special thanks to the following projects:

- [GPUI](https://github.com/zed-industries/gpui)
- [GPUI Kit](https://github.com/longbridge/gpui-kit)
- [Hugeicons](https://github.com/hugeicons/hugeicons)
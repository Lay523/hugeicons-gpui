# hugeicons-gpui

[![Crates.io](https://img.shields.io/crates/v/hugeicons-gpui.svg)](https://crates.io/crates/hugeicons-gpui)
[![Documentation](https://docs.rs/hugeicons-gpui/badge.svg)](https://docs.rs/hugeicons-gpui)
[![License](https://img.shields.io/crates/l/hugeicons-gpui.svg)](LICENSE)

[English](README.md) | 简体中文

适用于 GPUI、GPUI Fast 和 GPUI Kit 的 [Hugeicons](https://github.com/hugeicons/hugeicons) 图标库。

提供 6,000+ 个 SVG 图标，支持类型安全的图标名称、自定义样式、按需资源嵌入以及 GPUI Kit 集成。

**[在线预览](https://nedroe.github.io/hugeicons-gpui/)** · [API 文档](https://docs.rs/hugeicons-gpui) · [Crates.io](https://crates.io/crates/hugeicons-gpui)

## 特性

- 收录 Hugeicons 官方仓库中的 6,000+ 个 SVG 图标。
- 类型安全的图标名称，支持 IDE 自动补全。
- 支持 GPUI 和 GPUI Fast。
- 通过 `gpui_kit!` 宏兼容 GPUI Kit 组件。
- 支持全量和按需嵌入 SVG 资源。
- 支持自定义大小、颜色和旋转角度。
- 支持直接渲染 SVG 字节数据。
- 支持多个资源源组合及回退加载。
- Cargo 构建期间离线生成图标代码。

## 安装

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
> 每个应用请选择一个 GPUI 后端。使用 GPUI Fast 时，请禁用 `hugeicons-gpui` 的默认 feature，并启用 `gpui-fast`。

## 快速开始

在创建窗口之前注册 `HugeiconsAssets`。

```rust
use hugeicons_gpui::HugeiconsAssets;

fn main() {
    gpui_platform::application()
        .with_assets(HugeiconsAssets)
        .run(|cx| {
            // 初始化应用
        });
}
```

随后即可在视图中直接使用图标。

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

## 使用方式

### IconName

`IconName` 可以直接作为 GPUI 元素使用，并继承父元素的文字大小和颜色。

```rust
div()
    .text_xl()
    .text_color(rgb(0x087965))
    .child(IconName::Home)
```

### 自定义大小

```rust
use hugeicons_gpui::{Icon, IconName, Size};

Icon::new(IconName::Search)
    .with_size(px(32.))
```

也可以使用预定义尺寸。

```rust
Icon::new(IconName::Search)
    .with_size(Size::Large)
```

### 自定义颜色

```rust
Icon::new(IconName::Heart)
    .text_color(rgb(0xef4444))
```

### 旋转图标

```rust
Icon::new(IconName::Star)
    .rotate(radians(0.25))
```

### SVG 字节数据

直接使用内嵌的 SVG 字节数据渲染图标，无需注册 AssetSource。

```rust
use hugeicons_gpui::{Icon, embedded};

Icon::from_data(embedded::Star.1)
    .with_size(px(32.))
    .rotate(radians(0.25))
```

### 获取资源路径

```rust
let path = IconName::Search.path();

assert_eq!(path, "hugeicons/search-01.svg");
```

### 遍历全部图标

```rust
for icon in IconName::ALL {
    println!("{icon:?}: {}", icon.path());
}
```

## 资源管理

### 全量资源

注册完整的原生图标资源。

```rust
use hugeicons_gpui::HugeiconsAssets;

gpui_platform::application()
    .with_assets(HugeiconsAssets)
```

Debug 构建时从磁盘读取 SVG 文件，Release 构建时将 SVG 资源嵌入二进制文件。

### 按需嵌入

使用 `icon_assets!` 宏生成只包含指定图标的资源源。

```rust
use hugeicons_gpui::icon_assets;

icon_assets!(pub AppAssets, [
    Home,
    Search,
    Heart,
    Settings,
]);
```

注册生成的资源源。

```rust
gpui_platform::application()
    .with_assets(AppAssets)
```

适合只使用少量图标的应用，可以减少嵌入的资源数量。

### 组合多个资源源

将 Hugeicons 与应用已有的资源组合使用。

```rust
use hugeicons_gpui::HugeiconsAssets;

gpui_platform::application()
    .with_assets(HugeiconsAssets.with_fallback(AppAssets))
```

Hugeicons 优先加载匹配的图标资源，其他资源请求交由后备资源源处理。

## GPUI Kit 集成

`gpui_kit!` 宏可以生成兼容 GPUI Kit 的图标类型，并实现 `IconNamed` 和 `IntoElement` 等 trait。

只有调用该宏的应用需要依赖 GPUI Kit。

### 全量生成

```rust
hugeicons_gpui::gpui_kit!();
```

默认生成公开的 `HugeIcon` 类型。

### 自定义类型名称

```rust
hugeicons_gpui::gpui_kit!(pub MyIcon);
```

### 按需生成

只生成应用需要的图标关联常量。

```rust
hugeicons_gpui::gpui_kit!(pub HugeIcon, [
    Home,
    Search,
    Heart,
    Settings,
]);
```

`gpui_kit!` 控制适配器关联常量的生成数量，`icon_assets!` 控制嵌入的 SVG 资源数量。

### 注册资源

同时注册 Hugeicons 和 GPUI Kit 内置资源。

```rust
use gpui_kit::assets::Assets;
use hugeicons_gpui::HugeiconsAssets;

fn main() {
    gpui_kit::application()
        .with_assets(HugeiconsAssets.with_fallback(Assets))
        .run(|cx| {
            gpui_kit::init(cx);

            // 创建应用窗口
        });
}
```

### 在 GPUI Kit 组件中使用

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

### 类型转换

支持与原始 `IconName` 双向转换。

```rust
use hugeicons_gpui::IconName;

let icon: HugeIcon = IconName::Search.into();

let name: IconName = icon.into();
```

### 依赖重命名

如果在 `Cargo.toml` 中为 GPUI Kit 设置了其他依赖名称，可以将其传递给宏。

```rust
hugeicons_gpui::gpui_kit!(pub HugeIcon, kit);
```

也可以同时使用依赖重命名和按需生成。

```rust
hugeicons_gpui::gpui_kit!(pub HugeIcon, kit, [
    Home,
    Search,
    Settings,
]);
```

## Cargo Features

| Feature | 默认启用 | 说明 |
| --- | :---: | --- |
| `gpui` | 是 | 标准 GPUI 支持 |
| `gpui-fast` | 否 | GPUI Fast 支持 |
| `bundled` | 是 | 内嵌 SVG 资源及资源源支持 |

### 仅使用图标目录

如果只需要图标名称和路径，可以禁用所有默认 feature。

```toml
[dependencies]
hugeicons-gpui = { version = "0.0.1", default-features = false }
```

```rust
use hugeicons_gpui::IconName;

println!("{}", IconName::Search.path());
println!("{}", IconName::ALL.len());
```

此模式无需启用 GPUI 后端，也无需嵌入 SVG 资源。

## 示例

所有示例均位于独立的 Cargo 工作区中，各示例包分别管理自己的平台依赖，主库无需直接依赖 GPUI Kit 和示例使用的平台库。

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

克隆仓库并进入示例工作区。

```bash
git clone https://github.com/NedRoe/hugeicons-gpui.git
cd hugeicons-gpui/examples
```

### GPUI 基础示例

演示按需嵌入资源、自定义图标样式、旋转以及直接加载 SVG 字节数据。

```bash
cargo run --bin basic
```

### 全部图标预览

浏览完整图标库，支持名称搜索、尺寸切换、键盘导航以及复制图标名称。

```bash
cargo run --bin preview
```

### GPUI Fast

演示在 GPUI Fast 后端中使用 Hugeicons。

```bash
cargo run -p demo-gpui-fast
```

### GPUI Kit

演示 Hugeicons 与 GPUI Kit 的联合使用，通过两排按钮对比 GPUI Kit 内置图标和 Hugeicons。

```bash
cargo run -p demo-gpui-kit
```

### 运行测试

依次运行所有示例包的测试。

```bash
sh test.sh
```

也可以单独运行指定示例包的测试。

```bash
cargo test --locked -p demo-gpui
cargo test --locked -p demo-gpui-fast
cargo test --locked -p demo-gpui-kit
```

> [!WARNING]
> 请避免在 examples 工作区中执行 `cargo build --workspace` 或 `cargo test --workspace`。Cargo 可能合并共享依赖的 GPUI 和 GPUI Fast feature，导致后端冲突。

## 图标命名规则

同步脚本会将 SVG 文件名转换为 Rust 标识符。

| SVG 文件名 | Rust 标识符 |
| --- | --- |
| `home-01.svg` | `IconName::Home` |
| `search-01.svg` | `IconName::Search` |
| `search-02.svg` | `IconName::Search02` |
| `arrow-down.svg` | `IconName::ArrowDown` |
| `heart.svg` | `IconName::Heart` |

主要命名规则包括：

- 将文件名转换为 PascalCase。
- 将开头的数字转换为英文单词。
- 发生命名冲突时，优先使用非数字开头的文件名。
- 当不存在无编号的同名图标时，省略 `01` 后缀。
- 其余命名冲突使用 `Alt2`、`Alt3` 等后缀处理。

例如，当不存在 `search.svg` 时：

```text
Search   = hugeicons/search-01.svg
Search02 = hugeicons/search-02.svg
```

当存在 `search.svg` 时：

```text
Search   = hugeicons/search.svg
Search01 = hugeicons/search-01.svg
Search02 = hugeicons/search-02.svg
```

## 同步上游图标

图标来源于官方 [Hugeicons 仓库](https://github.com/hugeicons/hugeicons/tree/main/icons)。

正常的 Cargo 构建直接使用仓库中的 SVG 文件和索引。只有同步上游图标时才需要 Python 和网络访问。

### 环境要求

- Python 3.11+
- Git
- curl

以下命令均在项目根目录执行。

### 同步最新版本

```bash
python3 scripts/sync.py
```

### 检查锁定版本

```bash
python3 scripts/sync.py --locked --check
```

### 同步指定提交

```bash
python3 scripts/sync.py --rev <commit-sha>
```

同步脚本负责维护 SVG 文件、图标索引、上游许可证和 `upstream.json`。

`build.rs` 负责根据本地文件生成对应的 Rust 图标代码。

## 许可证

本项目采用 MIT 许可证。

- [项目许可证](LICENSE)
- [Hugeicons 许可证](LICENSE-Hugeicons.md)

## 鸣谢

感谢以下优秀的开源项目：

- [GPUI](https://github.com/zed-industries/gpui)
- [GPUI Kit](https://github.com/longbridge/gpui-kit)
- [Hugeicons](https://github.com/hugeicons/hugeicons)
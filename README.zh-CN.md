# hugeicons-gpui

[English](README.md) · [在线图标预览](https://nedroe.github.io/hugeicons-gpui/) · [crates.io](https://crates.io/crates/hugeicons-gpui) · [docs.rs](https://docs.rs/hugeicons-gpui)

在 GPUI 或 GPUI Fast 中，把 [Hugeicons](https://github.com/hugeicons/hugeicons) SVG 当作有类型的 Rust 元素使用。在预览里找到图标，复制 `IconName::Search` 这样的名称，就能用在视图中。可以加载完整图标库，也可以只打包应用实际用到的 SVG。

## 浏览图标

**[打开在线图标预览](https://nedroe.github.io/hugeicons-gpui/)**，按 Rust 名称或 SVG 文件名搜索，查看 16、24、32、48 px 效果，并复制选中图标的 Rust 名称。网页版不需要安装 Rust。

仓库也提供原生示例。克隆仓库后，用稳定版 Rust 工具链运行：

| 示例 | 命令 | 演示内容 |
| --- | --- | --- |
| 图标浏览器 | `cargo run --locked --example preview` | 搜索、键盘导航、复制 Rust 名称 |
| 按需打包 | `cargo run --locked --example basic` | 少量内嵌图标、原始 SVG 字节和图标样式 |
| GPUI Fast 工具栏 | `cargo run --locked --example gpui_kit --no-default-features --features gpui-fast,bundled` | 同时使用图标资源和应用自身的资源 |

示例在 macOS 上启用 `font-kit`，在 Linux 上启用 X11。如果 Xcode 提示缺少 Metal 编译器，执行 `xcodebuild -downloadComponent MetalToolchain`。

## 快速开始：GPUI

在应用的 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
hugeicons-gpui = "0.0.1"
gpui = { version = "=0.3.0", default-features = false }
gpui_platform = { version = "=0.3.0", features = ["font-kit", "x11"] }
```

打开窗口前，在创建 application 时注册资源源：

```rust
use hugeicons_gpui::HugeiconsAssets;

let app = gpui_platform::application().with_assets(HugeiconsAssets);
```

然后在视图中直接使用 `IconName`。它默认继承周围的文字大小和颜色；需要显式设置时，改用 `Icon`。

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

## 选一种图标加载方式

- **完整图标库：** 原生应用注册 `HugeiconsAssets`。Debug 构建从磁盘读取 SVG，Release 构建将 SVG 嵌入应用。
- **已有应用资源：** 注册 `HugeiconsAssets.with_fallback(app_assets)`。图标资源源优先处理匹配的路径。
- **只打包所用图标：** 用 `icon_assets!` 内嵌列出的图标。生成的资源源对未列出的路径返回 `Ok(None)`。
- **直接使用 SVG 字节：** 启用 `bundled` 后，`Icon::new(IconName::Star).data(embedded::Star.1)` 可以跳过路径查找。通过 `hugeicons_gpui::embedded` 访问内嵌字节。

例如，只为工具栏打包三个图标：

```rust
use hugeicons_gpui::icon_assets;

icon_assets!(pub ToolbarAssets, [Home, Search, Heart]);
let app = gpui_platform::application().with_assets(ToolbarAssets);
```

## GPUI Fast 与 Cargo feature

每次构建只选一个后端。使用 GPUI Fast 时，关闭默认 feature，并使用对应的平台 crate：

```toml
[dependencies]
hugeicons-gpui = { version = "0.0.1", default-features = false, features = ["gpui-fast", "bundled"] }
gpui = { package = "gpui-fast", version = "=0.1.23", default-features = false }
gpui_platform = { package = "gpui-fast-platform", version = "=0.1.23", features = ["font-kit", "x11"] }
```

| Feature | 默认启用 | 作用 |
| --- | --- | --- |
| `gpui` | 是 | 支持标准 GPUI 元素 |
| `gpui-fast` | 否 | 支持 GPUI Fast 元素 |
| `bundled` | 是 | 提供内嵌 SVG 常量、搭配后端按需打包，以及完整的原生图标资源源 |

关闭 `bundled` 后，由应用自身的资源源提供 `IconName::path()` 返回的路径。即使关闭所有 feature，仍可使用 `IconName::ALL` 和 `IconName::path()`。

## 维护图标目录

普通 Cargo 构建使用仓库中已有的 SVG 和索引，不需要 Python，也不会从上游下载图标。需要保存用户选择时，存资源路径，不要存枚举序号。例如：没有 `search.svg` 时，`search-01.svg` 对应 `Search`；两个文件都存在时，编号文件对应 `Search01`。

维护图标目录时，在仓库根目录运行以下命令，需要 Python 3.11+ 和 curl：

```sh
python3 scripts/sync.py --locked --check
python3 scripts/sync.py
```

第一条只校验锁定的图标目录，不写文件。第二条从上游 `main` 更新 SVG、索引、许可证和 `upstream.json`。需要指定上游提交时使用 `--rev <full-commit-SHA>`；发布前检查 Rust 图标名称是否有变化。

## 许可证与致谢

Rust 库和上游图标均采用 MIT 许可。详见 [LICENSE](LICENSE) 和 [LICENSE-Hugeicons.md](LICENSE-Hugeicons.md)。

感谢 [Hugeicons](https://github.com/hugeicons/hugeicons)、[GPUI](https://github.com/zed-industries/gpui) 和 [GPUI Kit](https://github.com/longbridge/gpui-kit)。

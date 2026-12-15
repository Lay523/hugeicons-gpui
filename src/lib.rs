//! Typed SVG icons for GPUI and GPUI Fast.
//!
//! Each [`IconName`] maps to one upstream file. Use a name directly as a child
//! to inherit the current text size and color, or wrap it in `Icon` to set
//! an explicit size, color, SVG source, or transformation.
//!
//! # Register assets
//!
//! With the default features, pass `HugeiconsAssets` to the native application
//! before opening a window. For a small set, use `icon_assets!` instead.
//!
//! ```no_run
//! # #[cfg(all(feature = "gpui", feature = "bundled", not(feature = "gpui-fast"), not(target_family = "wasm")))]
//! # {
//! use gpui::{div, px, rgb, IntoElement, ParentElement};
//! use hugeicons_gpui::{HugeiconsAssets, Icon, IconName};
//!
//! let app = gpui_platform::application().with_assets(HugeiconsAssets);
//! fn toolbar() -> impl IntoElement {
//!     div().child(IconName::Home).child(
//!         Icon::new(IconName::Search).with_size(px(20.)).text_color(rgb(0x087968))
//!     )
//! }
//! # }
//! ```
//!
//! # Feature selection
//!
//! - `gpui` (default) enables the standard GPUI components.
//! - `gpui-fast` selects GPUI Fast. Disable defaults and enable only one backend.
//! - `bundled` (default) exposes SVG constants and, with a backend, asset helpers.
//!   Without it, supply an asset source that resolves [`IconName::path`].
//! - With no features, the catalog and its paths remain available.
//!
//! ```
//! use hugeicons_gpui::IconName;
//! assert_eq!(IconName::Search.path(), "hugeicons/search-01.svg");
//! assert!(IconName::ALL.contains(&IconName::Search));
//! ```

#[cfg(feature = "gpui-fast")]
extern crate gpui_fast as gpui;
#[cfg(all(feature = "gpui-fast", test))]
extern crate gpui_fast_platform as gpui_platform;

#[cfg(any(feature = "gpui", feature = "gpui-fast"))]
mod icon;
#[cfg(not(any(feature = "gpui", feature = "gpui-fast")))]
mod icon {
    include!(concat!(env!("OUT_DIR"), "/icons.rs"));
}
pub use icon::IconName;
#[cfg(feature = "bundled")]
pub use icon::embedded;

#[cfg(any(feature = "gpui", feature = "gpui-fast"))]
mod sizing;
#[cfg(any(feature = "gpui", feature = "gpui-fast"))]
pub use {icon::Icon, sizing::Size};

#[cfg(all(
    feature = "bundled",
    any(feature = "gpui", feature = "gpui-fast"),
    not(target_family = "wasm")
))]
mod assets;

#[cfg(all(
    feature = "bundled",
    any(feature = "gpui", feature = "gpui-fast"),
    not(target_family = "wasm")
))]
pub use assets::{Combined, HugeiconsAssets};

#[cfg(feature = "bundled")]
#[doc(hidden)]
pub mod __private {
    pub use crate::icon::embedded::*;

    #[cfg(any(feature = "gpui", feature = "gpui-fast"))]
    pub use gpui::{AssetSource, Result, SharedString};
}

#[cfg(all(feature = "bundled", any(feature = "gpui", feature = "gpui-fast")))]
/// Define an asset source containing only the listed icons.
///
/// Pass a visibility, a struct name, and a list of `IconName` variants.
/// The generated unit struct borrows static SVG bytes. Unlisted paths
/// return `Ok(None)`. Requires `bundled` and one GPUI backend.
///
/// ```
/// # #[cfg(all(feature = "gpui", not(feature = "gpui-fast")))]
/// # {
/// use gpui::AssetSource;
/// use hugeicons_gpui::{icon_assets, IconName};
///
/// icon_assets!(pub ToolbarAssets, [Home, Search]);
/// assert!(ToolbarAssets.load(IconName::Home.path()).unwrap().is_some());
/// assert!(ToolbarAssets.load(IconName::Star.path()).unwrap().is_none());
/// # }
/// ```
#[macro_export]
macro_rules! icon_assets {
    ($vis:vis $name:ident, [$($icon:ident),* $(,)?]) => {
        #[derive(Clone, Copy, Debug, Default)]
        $vis struct $name;

        impl $crate::__private::AssetSource for $name {
            fn load(&self, path: &str) -> $crate::__private::Result<Option<::std::borrow::Cow<'static, [u8]>>> {
                $(if path == $crate::__private::$icon.0 {
                    return Ok(Some(::std::borrow::Cow::Borrowed($crate::__private::$icon.1)));
                })*
                let _ = path;
                Ok(None)
            }

            fn list(&self, path: &str) -> $crate::__private::Result<::std::vec::Vec<$crate::__private::SharedString>> {
                let paths: &[&str] = &[$($crate::__private::$icon.0),*];
                Ok(paths.iter().copied().filter(|name| name.starts_with(path)).map(Into::into).collect())
            }
        }
    };
}

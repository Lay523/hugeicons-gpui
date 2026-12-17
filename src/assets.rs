use anyhow::anyhow;
use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

/// The complete native SVG asset source, rooted at `hugeicons/`.
///
/// Register with `application().with_assets(HugeiconsAssets)`. In debug
/// builds rust-embed reads files from disk. Release builds embed the SVGs.
/// Unrelated paths return `Ok(None)`. Missing Hugeicons SVGs return an error. Use
/// [`Self::with_fallback`] to delegate missing paths to another source.
#[derive(rust_embed::RustEmbed)]
#[folder = "assets"]
#[include = "hugeicons/**/*.svg"]
pub struct HugeiconsAssets;

const PREFIX: &str = "hugeicons/";

fn is_icon_path(path: &str) -> bool {
    path.strip_prefix(PREFIX)
        .and_then(|file| file.strip_suffix(".svg"))
        .is_some_and(|stem| !stem.is_empty() && !stem.contains(['/', '\\']))
}

fn lookup(path: &str) -> Option<Cow<'static, [u8]>> {
    HugeiconsAssets::get(path).map(|file| file.data)
}

impl AssetSource for HugeiconsAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if !is_icon_path(path) {
            return Ok(None);
        }
        lookup(path)
            .map(Some)
            .ok_or_else(|| anyhow!("could not find asset at path \"{path}\""))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if !PREFIX.starts_with(path) && !path.starts_with(PREFIX) {
            return Ok(Vec::new());
        }
        Ok(Self::iter()
            .filter_map(|name| name.starts_with(path).then(|| name.into()))
            .collect())
    }
}

/// An asset source that checks Hugeicons first and merges both path listings.
pub struct Combined<A>(HugeiconsAssets, A);
impl HugeiconsAssets {
    /// Delegate missing paths to `other`. Hugeicons wins on path collisions.
    ///
    /// ```
    /// # #[cfg(all(feature="gpui",not(feature="gpui-fast")))]
    /// # {
    /// use gpui::AssetSource;
    /// use hugeicons_gpui::HugeiconsAssets;
    /// let assets = HugeiconsAssets.with_fallback(());
    /// assert!(assets.load("other/missing.svg").unwrap().is_none());
    /// # }
    /// ```
    pub fn with_fallback<A: AssetSource>(self, other: A) -> Combined<A> {
        Combined(self, other)
    }
}

impl<A: AssetSource> AssetSource for Combined<A> {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if !is_icon_path(path) {
            return self.1.load(path);
        }
        match lookup(path) {
            Some(bytes) => Ok(Some(bytes)),
            None => self.1.load(path),
        }
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = self.0.list(path)?;
        paths.extend(self.1.list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

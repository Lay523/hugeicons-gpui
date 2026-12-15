use crate::sizing::Size;
use gpui::{
    AnyElement, App, Hsla, IntoElement, Radians, RenderOnce, SharedString, StyleRefinement, Styled,
    Transformation, Window, prelude::FluentBuilder as _, svg,
};
use std::sync::Arc;

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

impl RenderOnce for IconName {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let text_style = window.text_style();
        svg()
            .path(self.path())
            .flex_shrink_0()
            .size(text_style.font_size.to_pixels(window.rem_size()))
            .text_color(text_style.color)
    }
}

impl From<IconName> for AnyElement {
    fn from(name: IconName) -> Self {
        name.into_any_element()
    }
}

/// The current SVG source. Clones share custom byte buffers.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Source {
    Path(SharedString),
    Data(Arc<[u8]>),
}

/// A styleable SVG element that inherits the surrounding text style by default.
///
/// ```
/// # #[cfg(all(feature="gpui", not(feature="gpui-fast")))]
/// # {
/// use gpui::{px, radians, rgb};
/// use hugeicons_gpui::{Icon, IconName};
/// let icon = Icon::new(IconName::Star)
///     .with_size(px(24.))
///     .text_color(rgb(0x087968))
///     .rotate(radians(0.25));
/// # }
/// ```
#[derive(Clone, IntoElement)]
pub struct Icon {
    style: StyleRefinement,
    source: Source,
    text_color: Option<Hsla>,
    size: Option<Size>,
    transformation: Option<Transformation>,
}

impl Icon {
    fn from_source(source: Source) -> Self {
        Self {
            style: StyleRefinement::default(),
            source,
            text_color: None,
            size: None,
            transformation: None,
        }
    }

    /// Start with an icon from the generated catalog.
    pub fn new(name: IconName) -> Self {
        Self::from_source(Source::Path(name.path().into()))
    }

    /// Create an icon from an application asset path.
    pub fn from_path(path: impl Into<SharedString>) -> Self {
        Self::from_source(Source::Path(path.into()))
    }

    /// Create an icon from raw SVG bytes.
    pub fn from_data(data: impl Into<Arc<[u8]>>) -> Self {
        Self::from_source(Source::Data(data.into()))
    }

    /// Replace the current transformation with a GPUI transformation.
    pub fn transform(mut self, transformation: Transformation) -> Self {
        self.transformation = Some(transformation);
        self
    }

    /// Replace the current transformation with a rotation in radians.
    pub fn rotate(mut self, radians: impl Into<Radians>) -> Self {
        self.transformation = Some(Transformation::rotate(radians));
        self
    }

    /// Return the style refinement applied to the inner SVG.
    pub fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }

    /// Override the inherited foreground color.
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    /// Set both dimensions using a [`Size`] preset or `gpui::px`. This overrides styled dimensions.
    pub fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let text_style = window.text_style();
        let text_size = text_style.font_size.to_pixels(window.rem_size());
        let text_color = self.text_color.unwrap_or(text_style.color);
        let has_base_size = self.style.size.width.is_some() || self.style.size.height.is_some();

        svg()
            .map(|mut this| {
                *this.style() = self.style;
                this
            })
            .flex_shrink_0()
            .text_color(text_color)
            .when(!has_base_size, |this| this.size(text_size))
            .when_some(self.size, |this, size| size.apply(this))
            .map(|this| match self.source {
                Source::Path(path) => this.path(path),
                Source::Data(data) => this.data(&data),
            })
            .when_some(self.transformation, |this, transformation| {
                this.with_transformation(transformation)
            })
    }
}

impl From<Icon> for AnyElement {
    fn from(icon: Icon) -> Self {
        icon.into_any_element()
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        Icon::style(self)
    }
}

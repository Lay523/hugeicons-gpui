use gpui::{Pixels, Styled};

/// An icon size preset or an explicit square size in logical pixels.
#[derive(Clone, Default, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    /// Explicit dimensions, e.g. `Size::Size(gpui::px(20.))`.
    Size(Pixels),
    /// Extra small, using GPUI’s `size_3`.
    XSmall,
    /// Small, using GPUI’s `size_3p5`.
    Small,
    /// Medium, the default preset, using GPUI’s `size_4`.
    #[default]
    Medium,
    /// Large, using GPUI’s `size_6`.
    Large,
}

impl Size {
    /// Return the explicit pixel value or the preset index (0 through 3), not its rendered size.
    pub fn as_f32(&self) -> f32 {
        match self {
            Size::Size(val) => val.as_f32(),
            Size::XSmall => 0.,
            Size::Small => 1.,
            Size::Medium => 2.,
            Size::Large => 3.,
        }
    }

    /// Return `xs`, `sm`, `md`, `lg`, or `custom`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Size::XSmall => "xs",
            Size::Small => "sm",
            Size::Medium => "md",
            Size::Large => "lg",
            Size::Size(_) => "custom",
        }
    }

    /// Parse a short or long preset name, ignoring ASCII case.
    ///
    /// Accepts `xs`/`xsmall`, `sm`/`small`, `md`/`medium` and `lg`/`large`.
    /// Unknown values fall back to [`Size::Medium`].
    ///
    /// ```
    /// use hugeicons_gpui::Size;
    /// assert_eq!(Size::from_str("LG"), Size::Large);
    /// ```
    pub fn from_str(size: &str) -> Self {
        match size.to_lowercase().as_str() {
            "xs" | "xsmall" => Size::XSmall,
            "sm" | "small" => Size::Small,
            "md" | "medium" => Size::Medium,
            "lg" | "large" => Size::Large,
            _ => Size::Medium,
        }
    }

    #[inline]
    pub(crate) fn apply<T: Styled>(self, element: T) -> T {
        match self {
            Self::Size(px) => element.size(px),
            Self::XSmall => element.size_3(),
            Self::Small => element.size_3p5(),
            Self::Medium => element.size_4(),
            Self::Large => element.size_6(),
        }
    }
}

impl From<Pixels> for Size {
    fn from(size: Pixels) -> Self {
        Size::Size(size)
    }
}

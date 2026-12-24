//! What a named thing may look like besides its name: an icon and a color.

use crate::color::Color;
use crate::icon::Icon;

/// The icon and the color picked for a thing, each optional.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Look {
    icon: Option<Icon>,
    color: Option<Color>,
}

impl Look {
    /// No icon and no color.
    pub const EMPTY: Self = Self {
        icon: None,
        color: None,
    };

    /// The same color, drawn as `icon` or as the default of its kind.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.icon = icon;
        self
    }

    /// The same icon, in `color` or in none.
    #[must_use]
    pub const fn tinted(mut self, color: Option<Color>) -> Self {
        self.color = color;
        self
    }

    /// The icon.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.icon
    }

    /// The color.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.color
    }
}

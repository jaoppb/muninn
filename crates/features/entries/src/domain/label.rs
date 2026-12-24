//! What an item is shown by: its name and, maybe, an icon and a color.

use muninn_core::color::Color;
use muninn_core::icon::Icon;

use super::Name;

/// A name and the icon and color picked for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    name: Name,
    icon: Option<Icon>,
    color: Option<Color>,
}

impl Label {
    /// `name` drawn as `icon`, or as the default of its kind.
    #[must_use]
    pub const fn new(name: Name, icon: Option<Icon>) -> Self {
        Self {
            name,
            icon,
            color: None,
        }
    }

    /// The name.
    #[must_use]
    pub const fn name(&self) -> &Name {
        &self.name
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

    /// The same icon and color under `name`.
    #[must_use]
    pub fn renamed(self, name: Name) -> Self {
        Self { name, ..self }
    }

    /// The same name drawn as `icon`.
    #[must_use]
    pub fn drawn(self, icon: Option<Icon>) -> Self {
        Self { icon, ..self }
    }

    /// The same name in `color`, or in none.
    #[must_use]
    pub fn tinted(self, color: Option<Color>) -> Self {
        Self { color, ..self }
    }
}

/// A name with no icon.
impl From<Name> for Label {
    fn from(name: Name) -> Self {
        Self::new(name, None)
    }
}

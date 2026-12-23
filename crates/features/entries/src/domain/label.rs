//! What an item is shown by: its name and, maybe, an icon.

use muninn_core::icon::Icon;

use super::Name;

/// A name and the icon picked for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    name: Name,
    icon: Option<Icon>,
}

impl Label {
    /// `name` drawn as `icon`, or as the default of its kind.
    #[must_use]
    pub const fn new(name: Name, icon: Option<Icon>) -> Self {
        Self { name, icon }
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

    /// The same icon under `name`.
    #[must_use]
    pub fn renamed(self, name: Name) -> Self {
        Self { name, ..self }
    }

    /// The same name drawn as `icon`.
    #[must_use]
    pub fn drawn(self, icon: Option<Icon>) -> Self {
        Self { icon, ..self }
    }
}

/// A name with no icon.
impl From<Name> for Label {
    fn from(name: Name) -> Self {
        Self::new(name, None)
    }
}

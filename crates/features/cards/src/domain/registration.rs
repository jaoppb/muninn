//! What a card is registered with: its editable values and how it looks.

use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::look::Look;

use super::CardDetails;

/// What a card is registered with: its editable values and its icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registration {
    details: CardDetails,
    look: Look,
}

/// A registration with no icon.
impl From<CardDetails> for Registration {
    fn from(details: CardDetails) -> Self {
        Self {
            details,
            look: Look::default(),
        }
    }
}

impl Registration {
    /// The same card drawn as `icon`, or as the default of its kind.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.look = self.look.drawn(icon);
        self
    }

    /// Its editable values.
    #[must_use]
    pub const fn details(&self) -> &CardDetails {
        &self.details
    }

    /// The icon picked for it.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.look.icon()
    }

    /// The same registration in `color`, or in none.
    #[must_use]
    pub const fn tinted(mut self, color: Option<Color>) -> Self {
        self.look = self.look.tinted(color);
        self
    }

    /// The icon and color picked for the card.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.look
    }

    /// The color picked for the card.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.look.color()
    }
}

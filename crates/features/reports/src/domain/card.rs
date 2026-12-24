//! A card as a month names it.

use muninn_core::money::Currency;

use super::{CardId, Label};

/// A card as a month names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    key: CardId,
    label: Label,
    currency: Currency,
}

impl Card {
    /// The card `card_id`, in `currency`.
    #[must_use]
    pub const fn new(card_id: CardId, label: Label, currency: Currency) -> Self {
        Self {
            key: card_id,
            label,
            currency,
        }
    }

    /// Its id.
    #[must_use]
    pub const fn card_id(&self) -> CardId {
        self.key
    }

    /// Its name and whether it is archived.
    #[must_use]
    pub const fn label(&self) -> &Label {
        &self.label
    }

    /// Its currency.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }
}

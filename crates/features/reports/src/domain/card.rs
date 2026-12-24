//! A card as a month names it.

use muninn_core::money::Currency;
use muninn_core::typed_id;

use super::{CardId, Label};

typed_id! {
    /// The id of a bank, which the `banks` slice owns.
    BankId
}

/// The bank of a card, as a month names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bank {
    key: BankId,
    label: Label,
}

impl Bank {
    /// The bank `bank_id`.
    #[must_use]
    pub const fn new(bank_id: BankId, label: Label) -> Self {
        Self {
            key: bank_id,
            label,
        }
    }

    /// Its id.
    #[must_use]
    pub const fn bank_id(&self) -> BankId {
        self.key
    }

    /// Its name, icon and whether it is archived.
    #[must_use]
    pub const fn label(&self) -> &Label {
        &self.label
    }
}

/// What a card holds and where it is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issued {
    currency: Currency,
    bank: Bank,
}

impl Issued {
    /// A card in `currency`, of `bank`.
    #[must_use]
    pub const fn new(currency: Currency, bank: Bank) -> Self {
        Self { currency, bank }
    }
}

/// A card as a month names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    key: CardId,
    label: Label,
    issued: Issued,
}

impl Card {
    /// The card `card_id`, as `issued`.
    #[must_use]
    pub const fn new(card_id: CardId, label: Label, issued: Issued) -> Self {
        Self {
            key: card_id,
            label,
            issued,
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
        self.issued.currency
    }

    /// Its bank.
    #[must_use]
    pub const fn bank(&self) -> &Bank {
        &self.issued.bank
    }
}

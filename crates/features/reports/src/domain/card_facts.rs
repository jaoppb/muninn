//! What a month knows of the cards.

use std::collections::BTreeMap;

use muninn_core::money::{Currency, Money, MoneyError};

use super::{Details, DueCharge, Totals};

/// What a month knows of the cards, what was bought in it and what is due in it, and all it
/// lists one by one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct CardFacts {
    bought: CardTotals,
    due: DueCharges,
    details: Details,
}

impl CardFacts {
    pub(super) fn empty() -> Self {
        Self::default()
    }

    pub(super) fn set_details(&mut self, details: Details) {
        self.details = details;
    }

    pub(super) const fn details(&self) -> &Details {
        &self.details
    }

    /// Counts `signed`, below zero, as bought.
    pub(super) fn buy(&mut self, signed: Money) -> Result<(), MoneyError> {
        self.bought.add(signed)
    }

    pub(super) fn set_bought(&mut self, bought: CardTotals) {
        self.bought = bought;
    }

    pub(super) fn set_due(&mut self, due: Vec<DueCharge>) {
        self.due = DueCharges(due);
    }

    pub(super) const fn bought(&self) -> &CardTotals {
        &self.bought
    }

    pub(super) fn due(&self) -> &[DueCharge] {
        &self.due.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct DueCharges(Vec<DueCharge>);

/// What the purchases on cards of a month add up to, per currency. No account holds them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardTotals(BTreeMap<Currency, Totals>);

impl CardTotals {
    /// Adds one purchase: `signed` is below zero.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a sum is out of range.
    pub fn add(&mut self, signed: Money) -> Result<(), MoneyError> {
        let currency = signed.currency();
        let sum = self
            .0
            .entry(currency)
            .or_insert_with(|| Totals::zero(currency));
        *sum = sum.moved(signed)?;
        Ok(())
    }

    /// The totals of `currency`, none without purchases.
    #[must_use]
    pub fn in_currency(&self, currency: Currency) -> Option<Totals> {
        self.0.get(&currency).copied()
    }

    /// The currencies with purchases.
    pub fn currencies(&self) -> impl Iterator<Item = Currency> + '_ {
        self.0.keys().copied()
    }
}

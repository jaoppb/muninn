//! Everything a card's statements are computed from, read once.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Currency, Money, MoneyError};

use super::dated::Dated;
use super::statement_purchase::Lined;
use super::{CardRefusal, LedgerStream, PortError};
use crate::domain::{CardProfile, CreditSpan, Credited, CycleHistory, Payment, Purchase};

pub(super) fn failed(error: MoneyError) -> CardRefusal {
    PortError::Failed(error.into()).into()
}

/// What was read of the card: its profile and days, its ledger and its purchases.
pub(super) struct Sheet {
    card: CardProfile,
    history: CycleHistory,
    stream: LedgerStream,
    purchases: Purchases,
}

struct Purchases(Vec<Lined>);

impl Sheet {
    /// The purchases and what they bill.
    pub(super) fn lined(&self) -> std::slice::Iter<'_, Lined> {
        self.purchases.0.iter()
    }

    pub(super) const fn new(
        card: CardProfile,
        history: CycleHistory,
        stream: LedgerStream,
    ) -> Self {
        Self {
            card,
            history,
            stream,
            purchases: Purchases(Vec::new()),
        }
    }

    pub(super) fn with_purchases(mut self, purchases: Vec<Purchase>) -> Result<Self, CardRefusal> {
        let lined = purchases
            .into_iter()
            .map(|purchase| Lined::new(purchase, &self.history));
        self.purchases = Purchases(lined.collect::<Result<_, _>>().map_err(failed)?);
        Ok(self)
    }

    pub(super) const fn card(&self) -> &CardProfile {
        &self.card
    }

    pub(super) const fn history(&self) -> &CycleHistory {
        &self.history
    }

    pub(super) const fn stream(&self) -> &LedgerStream {
        &self.stream
    }

    pub(super) const fn currency(&self) -> Currency {
        self.card.card().details().limit().money().currency()
    }

    pub(super) const fn zero(&self) -> Money {
        Money::new(0, self.currency())
    }

    /// The installments on a statement less the credits of its refunds.
    pub(super) fn net(&self, closing: CalendarDate) -> Result<Money, MoneyError> {
        let mut nets = self
            .purchases
            .0
            .iter()
            .map(|found| found.net(closing, self.zero()));
        nets.try_fold(self.zero(), |sum, net| sum.checked_add(net?))
    }

    pub(super) fn carried_line(&self, closing: CalendarDate) -> Result<Money, MoneyError> {
        let ledger = self.stream.ledger();
        let mut lines = ledger.carried_into(closing, &self.history);
        lines.try_fold(self.zero(), Money::checked_add)
    }

    /// What a statement adds up to before any credit carried into it.
    fn owed(&self, closing: CalendarDate) -> Result<Money, MoneyError> {
        self.net(closing)?.checked_add(self.carried_line(closing)?)
    }

    pub(super) fn credits(&self) -> impl Iterator<Item = CalendarDate> {
        let billed = self.purchases.0.iter();
        let credits = billed.flat_map(|found| found.billed().credits());
        credits.map(Credited::closing)
    }

    /// What is left of a statement before any credit carried into it, below zero when more
    /// was paid than it adds up to.
    fn left(&self, closing: CalendarDate) -> Result<Money, MoneyError> {
        let settled = self.stream.ledger().settled(closing, self.currency())?;
        self.owed(closing)?.checked_sub(settled)
    }

    /// The sheet as of `today`, with the credit each statement receives.
    pub(super) fn as_of(&self, today: CalendarDate) -> Result<Dated<'_>, CardRefusal> {
        let paid = self.stream.ledger().active().map(Payment::closing);
        let first = self.credits().chain(paid).min();
        let span = CreditSpan::new(&self.history, first, today);
        let credits = span.carried(|closing| self.left(closing));
        Ok(Dated::new(self, today, credits.map_err(failed)?))
    }
}

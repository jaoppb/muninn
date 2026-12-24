//! Everything a card's statements are computed from, read once.

use std::collections::BTreeSet;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::StreamVersion;
use muninn_core::money::{Currency, Money};

use super::{CardRefusal, LedgerStream, PortError};
use crate::domain::{
    Balance, Bought, CardProfile, CycleHistory, Installment, Payment, Purchase, Statement,
    StatementStatus,
};

/// When a statement closed or closes, and when it is due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementDates {
    closing: CalendarDate,
    due: CalendarDate,
}

impl StatementDates {
    /// The closing date, which names the statement.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }

    /// The due date.
    #[must_use]
    pub const fn due(&self) -> CalendarDate {
        self.due
    }
}

/// A statement as the list shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementSummary {
    dates: StatementDates,
    status: StatementStatus,
    balance: Balance,
}

impl StatementSummary {
    /// Its dates.
    #[must_use]
    pub const fn dates(&self) -> StatementDates {
        self.dates
    }

    /// Where it stands.
    #[must_use]
    pub const fn status(&self) -> StatementStatus {
        self.status
    }

    /// Its sums.
    #[must_use]
    pub const fn balance(&self) -> Balance {
        self.balance
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Purchases(Vec<Purchase>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Payments(Vec<Payment>);

/// The installment of a purchase that is on one statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementPurchase {
    purchase: Purchase,
    installment: Installment,
}

impl StatementPurchase {
    /// The purchase.
    #[must_use]
    pub const fn purchase(&self) -> &Purchase {
        &self.purchase
    }

    /// Which of its installments, and what it adds to the statement.
    #[must_use]
    pub const fn installment(&self) -> Installment {
        self.installment
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Lined(Vec<StatementPurchase>);

/// What a statement is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementLines {
    purchases: Lined,
    carried: Money,
    payments: Payments,
}

impl StatementLines {
    /// The installments of purchases on it, the newest purchase first.
    #[must_use]
    pub fn purchases(&self) -> &[StatementPurchase] {
        &self.purchases.0
    }

    /// The line carried from the statement before, zero without one.
    #[must_use]
    pub const fn carried(&self) -> Money {
        self.carried
    }

    /// The payments of it that count, oldest first.
    #[must_use]
    pub fn payments(&self) -> &[Payment] {
        &self.payments.0
    }
}

/// One statement in full.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementView {
    summary: StatementSummary,
    lines: StatementLines,
    version: StreamVersion,
}

impl StatementView {
    /// Its dates, status and sums.
    #[must_use]
    pub const fn summary(&self) -> StatementSummary {
        self.summary
    }

    /// Its lines.
    #[must_use]
    pub const fn lines(&self) -> &StatementLines {
        &self.lines
    }

    /// The version an action on it names.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

/// What was read of the card: its profile and days, its ledger and its purchases.
pub(super) struct Sheet {
    card: CardProfile,
    history: CycleHistory,
    stream: LedgerStream,
    purchases: Purchases,
}

impl Sheet {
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

    pub(super) fn with_purchases(mut self, purchases: Vec<Purchase>) -> Self {
        self.purchases = Purchases(purchases);
        self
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

    fn bought(&self, closing: CalendarDate) -> impl Iterator<Item = StatementPurchase> {
        let every = self.purchases.0.iter();
        every.filter_map(move |purchase| {
            let mut installments = purchase.installments(&self.history);
            let installment = installments.find(|found| found.closing() == closing)?;
            let purchase = purchase.clone();
            Some(StatementPurchase {
                purchase,
                installment,
            })
        })
    }

    fn total(&self, closing: CalendarDate) -> Result<Money, CardRefusal> {
        let zero = Money::new(0, self.currency());
        let mut amounts = self
            .bought(closing)
            .map(|found| found.installment().amount());
        let total = amounts.try_fold(zero, Money::checked_add);
        Ok(total.map_err(|error| PortError::Failed(error.into()))?)
    }

    fn due(&self, closing: CalendarDate) -> Result<CalendarDate, CardRefusal> {
        let set = self.stream.ledger().due_override(closing);
        let due = set.or_else(|| self.history.due_after(closing));
        Ok(due.ok_or_else(|| PortError::Failed("no due date".into()))?)
    }

    /// The summary of the statement closing on `closing`, as of `today`.
    pub(super) fn summary(
        &self,
        closing: CalendarDate,
        today: CalendarDate,
    ) -> Result<StatementSummary, CardRefusal> {
        let ledger = self.stream.ledger();
        let balance = ledger.balance(Bought::new(closing, self.total(closing)?), &self.history)?;
        let due = self.due(closing)?;
        Ok(StatementSummary {
            dates: StatementDates { closing, due },
            status: balance.status(Statement::as_of(closing, today).state()),
            balance,
        })
    }

    fn lines(&self, closing: CalendarDate) -> Result<StatementLines, CardRefusal> {
        let ledger = self.stream.ledger();
        let zero = Money::new(0, self.currency());
        let mut lines = ledger.carried_into(closing, &self.history);
        let carried = lines.try_fold(zero, Money::checked_add);
        let payments = ledger.active().filter(|found| found.closing() == closing);
        Ok(StatementLines {
            purchases: Lined(self.bought(closing).collect()),
            carried: carried.map_err(|error| PortError::Failed(error.into()))?,
            payments: Payments(payments.copied().collect()),
        })
    }

    /// The statement closing on `closing`. There is none when no statement of the card closes
    /// that day.
    pub(super) fn statement(
        &self,
        closing: CalendarDate,
        today: CalendarDate,
    ) -> Result<StatementView, CardRefusal> {
        let exists = self.history.closes_on(closing);
        exists.then_some(()).ok_or(CardRefusal::Unknown)?;
        Ok(StatementView {
            summary: self.summary(closing, today)?,
            lines: self.lines(closing)?,
            version: self.stream.shown(),
        })
    }

    /// The closing dates to list: with a purchase, a payment or a carried line, and the open
    /// one. Newest first.
    pub(super) fn closings(&self, today: CalendarDate) -> Vec<CalendarDate> {
        let installments = self.purchases.0.iter();
        let installments = installments.flat_map(|found| found.installments(&self.history));
        let open = self.history.closing_after(today);
        let bought = installments.map(|found| found.closing()).chain(open);
        let settled = self.stream.ledger().closings(&self.history);
        let every: BTreeSet<CalendarDate> = bought.chain(settled).collect();
        every.into_iter().rev().collect()
    }
}

//! What a statement adds up to.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Currency, Money, MoneyError};

use super::{Carry, Ledger, LedgerError, PayingAccountId, Payment};
use crate::domain::{CycleHistory, StatementState};

/// Where a statement stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementStatus {
    /// It has not closed.
    Open,
    /// Closed, with nothing paid on it.
    Closed,
    /// Closed, with something paid and something left.
    PartlyPaid,
    /// Closed, with nothing left: paid or carried.
    Paid,
}

/// The sums of one statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Balance {
    total: Money,
    paid: Money,
    outstanding: Money,
}

impl Balance {
    /// The purchases and the carried line.
    #[must_use]
    pub const fn total(&self) -> Money {
        self.total
    }

    /// What was paid on it.
    #[must_use]
    pub const fn paid(&self) -> Money {
        self.paid
    }

    /// What is left to pay or carry.
    #[must_use]
    pub const fn outstanding(&self) -> Money {
        self.outstanding
    }

    /// Where it stands, being `state`.
    #[must_use]
    pub const fn status(&self, state: StatementState) -> StatementStatus {
        status(*self, state)
    }
}

const fn status(balance: Balance, state: StatementState) -> StatementStatus {
    if matches!(state, StatementState::Open) {
        return StatementStatus::Open;
    }
    if balance.outstanding.minor_units() <= 0 {
        return StatementStatus::Paid;
    }
    if balance.paid.minor_units() > 0 {
        return StatementStatus::PartlyPaid;
    }
    StatementStatus::Closed
}

/// A statement by its closing date, and what its purchases add up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bought {
    closing: CalendarDate,
    purchases: Money,
}

impl Bought {
    /// `purchases` on the statement closing on `closing`.
    #[must_use]
    pub const fn new(closing: CalendarDate, purchases: Money) -> Self {
        Self { closing, purchases }
    }
}

fn sum(currency: Currency, amounts: impl Iterator<Item = Money>) -> Result<Money, LedgerError> {
    let mut amounts = amounts;
    let summed = amounts.try_fold(Money::new(0, currency), Money::checked_add);
    summed.map_err(|_: MoneyError| LedgerError::Amounts)
}

impl Ledger {
    fn paying(&self, closing: CalendarDate) -> impl Iterator<Item = &Payment> {
        self.active()
            .filter(move |found| found.closing() == closing)
    }

    /// The closing dates that have a payment or receive a carried line.
    pub fn closings(&self, history: &CycleHistory) -> impl Iterator<Item = CalendarDate> {
        let paid = self.active().map(Payment::closing);
        let carried = self
            .active()
            .filter(|found| found.settlement().carry().is_some());
        let carried = carried.filter_map(|found| history.closing_after(found.closing()));
        paid.chain(carried)
    }

    /// The lines carried into the statement closing on `closing`.
    pub fn carried_into(
        &self,
        closing: CalendarDate,
        history: &CycleHistory,
    ) -> impl Iterator<Item = Money> {
        let from = self
            .active()
            .filter(move |found| history.closing_after(found.closing()) == Some(closing));
        let lines = from.filter_map(|found| found.settlement().carry());
        lines.map(|carry| carry.line())
    }

    /// The sums of a statement.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Amounts`].
    pub fn balance(&self, bought: Bought, history: &CycleHistory) -> Result<Balance, LedgerError> {
        let Bought { closing, purchases } = bought;
        let currency = purchases.currency();
        let carried = self.carried_into(closing, history);
        let total = sum(currency, carried.chain([purchases]))?;
        let paid = self
            .paying(closing)
            .map(|found| found.settlement().amount());
        let paid = sum(currency, paid)?;
        let carried = self
            .paying(closing)
            .filter_map(|found| found.settlement().carry());
        let covered = sum(currency, carried.map(|carry: Carry| carry.covered()))?;
        let left = total.checked_sub(paid);
        let left = left.and_then(|left| left.checked_sub(covered));
        Ok(Balance {
            total,
            paid,
            outstanding: left.map_err(|_| LedgerError::Amounts)?,
        })
    }

    /// What the payments give back to the limit: what was paid less the interest carried.
    ///
    /// # Errors
    ///
    /// [`LedgerError::Amounts`].
    pub fn freed(&self, currency: Currency) -> Result<Money, LedgerError> {
        let paid = sum(
            currency,
            self.active().map(|found| found.settlement().amount()),
        )?;
        let carries = self.active().filter_map(|found| found.settlement().carry());
        let interest: Result<Vec<_>, _> = carries.map(|carry| carry.interest()).collect();
        let interest = sum(
            currency,
            interest.map_err(|_| LedgerError::Amounts)?.into_iter(),
        )?;
        paid.checked_sub(interest).map_err(|_| LedgerError::Amounts)
    }

    /// The accounts that paid, the most used first and of those the latest.
    #[must_use]
    pub fn accounts_by_use(&self) -> Vec<PayingAccountId> {
        let used: Vec<_> = self
            .active()
            .map(|found| found.funding().account())
            .collect();
        let mut ranked: Vec<PayingAccountId> = used.iter().rev().copied().collect();
        let mut seen = std::collections::HashSet::new();
        ranked.retain(|account| seen.insert(*account));
        let count = |wanted: &PayingAccountId| used.iter().filter(|found| *found == wanted).count();
        ranked.sort_by_key(|account| std::cmp::Reverse(count(account)));
        ranked
    }
}

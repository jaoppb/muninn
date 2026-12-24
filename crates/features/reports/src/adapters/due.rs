//! When each installment of a card purchase is due. Both adapters compute it through this.

use std::collections::BTreeMap;

use muninn_cards::events::{CycleChange, CycleHistory};
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Money, MoneyError};

use super::changes::Posted;
use crate::domain::Month;

/// The closing and due days a card had and the due dates set by hand.
#[derive(Debug, Clone, Default)]
pub(super) struct CardDays {
    changes: Vec<CycleChange>,
    set: BTreeMap<CalendarDate, CalendarDate>,
}

impl CardDays {
    /// Notes the days the card has from a day on, after those noted before.
    pub(super) fn change(&mut self, change: CycleChange) {
        self.changes.push(change);
    }

    /// The days, oldest first.
    pub(super) fn changes(&self) -> &[CycleChange] {
        &self.changes
    }

    /// Notes the due date set for the statement closing on `closing`.
    pub(super) fn set_due(&mut self, closing: CalendarDate, due: CalendarDate) {
        self.set.insert(closing, due);
    }

    fn due(&self, history: &CycleHistory, closing: CalendarDate) -> Option<CalendarDate> {
        let set = self.set.get(&closing).copied();
        set.or_else(|| history.due_after(closing))
    }

    fn due_month(&self, history: &CycleHistory, closing: CalendarDate) -> Option<Month> {
        self.due(history, closing).map(Month::containing)
    }

    /// The installments of a card purchase that are due in `month`, as amounts above zero, and
    /// the credits of its refunds on statements due then, below it.
    pub(super) fn due_in(&self, purchase: &Posted, month: Month) -> Result<Vec<Money>, MoneyError> {
        let history = CycleHistory::new(self.changes.clone());
        let Some(billable) = purchase.billable() else {
            return Ok(Vec::new());
        };
        let billed = billable.billed(&history)?;
        let due = |closing| self.due_month(&history, closing) == Some(month);
        let parts = billed.installments().iter();
        let parts = parts.filter(|found| due(found.closing()));
        let mut found: Vec<Money> = parts.map(|part| (*part).amount()).collect();
        let credits = billed.credits().iter();
        let credits = credits.filter(|found| due(found.closing()));
        for credit in credits.filter(|found| found.credit().minor_units() > 0) {
            found.push(credit.credit().checked_neg()?);
        }
        Ok(found)
    }
}

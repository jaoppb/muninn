//! When each installment of a card purchase is due. Both adapters compute it through this.

use std::collections::BTreeMap;

use muninn_cards::events::{CycleChange, CycleHistory};
use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;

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

    /// The installments of a card purchase that are due in `month`, as amounts above zero.
    pub(super) fn due_in(&self, purchase: &Posted, month: Month) -> Vec<Money> {
        let history = CycleHistory::new(self.changes.clone());
        let parts = purchase.installments().into_iter();
        let parts = parts.zip(history.closings_after(purchase.date()));
        let due = parts.filter(|(_, closing)| self.due_month(&history, *closing) == Some(month));
        due.map(|(part, _)| part).collect()
    }
}

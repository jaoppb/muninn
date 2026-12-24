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

    /// Notes the due date set for the statement closing on `closing`.
    pub(super) fn set_due(&mut self, closing: CalendarDate, due: CalendarDate) {
        self.set.insert(closing, due);
    }

    fn due(&self, history: &CycleHistory, closing: CalendarDate) -> Option<CalendarDate> {
        let set = self.set.get(&closing).copied();
        set.or_else(|| history.due_after(closing))
    }

    /// The installments of a card purchase that are due in `month`, as amounts above zero.
    pub(super) fn due_in(&self, purchase: &Posted, month: Month) -> Vec<Money> {
        let Some(carded) = purchase.card() else {
            return Vec::new();
        };
        let signed = purchase.signed();
        let billed = Money::new(signed.minor_units().saturating_neg(), signed.currency());
        let history = CycleHistory::new(self.changes.clone());
        let parts = carded.plan.parts(billed).into_iter();
        let parts = parts.zip(history.closings_after(purchase.date()));
        let due = parts.filter(|(_, closing)| {
            let due = self.due(&history, *closing);
            due.is_some_and(|due| Month::containing(due) == month)
        });
        due.map(|(part, _)| part).collect()
    }
}

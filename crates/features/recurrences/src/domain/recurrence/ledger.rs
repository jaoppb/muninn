//! What a recurrence keeps about the occurrences something happened to.

use std::collections::BTreeMap;

use muninn_core::occurrence::{Refusal, State};

use super::RecurrenceError;
use crate::domain::occurrence::Record;
use crate::domain::{EntryId, Kept, Occurrence, Period};

/// The occurrences that were confirmed, skipped or adjusted, by their week or month.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Ledger(BTreeMap<Period, Record>);

/// `record` as the occurrence of `period`, when it was confirmed or skipped.
fn dated(period: Period, record: Record) -> Option<Kept> {
    let date = record.settled()?;
    Some(Kept::new(Occurrence::new(period, date), record))
}

impl Ledger {
    /// What is kept about the occurrence of `period`: nothing, unless something happened.
    pub(super) fn record(&self, period: Period) -> Record {
        self.0.get(&period).copied().unwrap_or_default()
    }

    /// Replaces the record of `period` with what `change` makes of it.
    pub(super) fn turn(
        &mut self,
        period: Period,
        change: impl FnOnce(Record) -> Result<Record, Refusal>,
    ) -> Result<(), RecurrenceError> {
        let next = change(self.record(period))?;
        self.0.insert(period, next);
        Ok(())
    }

    /// The confirmed and skipped occurrences, on the dates they were settled with.
    pub(super) fn settled(&self) -> impl Iterator<Item = Kept> + '_ {
        let kept = self.0.iter();
        kept.filter_map(|(period, record)| dated(*period, *record))
    }

    /// The latest week or month something is kept about.
    pub(super) fn latest(&self) -> Option<Period> {
        self.0.keys().next_back().copied()
    }

    /// The week or month of the occurrence that `entry` confirms.
    pub(super) fn confirmed_by(&self, entry: EntryId) -> Option<Period> {
        let wanted = State::Confirmed(entry);
        let mut kept = self.0.iter();
        let found = kept.find(|(_, record)| *record.standing().state() == wanted);
        found.map(|(period, _)| *period)
    }
}

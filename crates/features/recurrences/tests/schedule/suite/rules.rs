//! An occurrence of a recurrence keeps the rules every kind of occurrence keeps.

use muninn_core::Uuid;
use muninn_core::event_store::Aggregate as _;
use muninn_core::occurrence::{Refusal, Standing};
use muninn_core::testing::occurrence::{Subject, check};
use muninn_recurrences::domain::{
    Adjustment, EntryId, Period, Reach, Recurrence, RecurrenceError, RecurrenceEvent,
};

use super::support::{day, late, period};

/// One occurrence of a recurrence, changed through its events.
#[cfg(test)]
struct Dated {
    recurrence: Recurrence,
    period: Period,
}

#[cfg(test)]
const fn refusal(error: RecurrenceError) -> Option<Refusal> {
    match error {
        RecurrenceError::OccurrenceConfirmed => Some(Refusal::Confirmed),
        RecurrenceError::OccurrenceSkipped => Some(Refusal::Skipped),
        RecurrenceError::OccurrenceNotSkipped => Some(Refusal::NotSkipped),
        RecurrenceError::OccurrenceNotConfirmed => Some(Refusal::NotConfirmed),
        _ => None,
    }
}

#[cfg(test)]
const fn refused(error: RecurrenceError) -> Refusal {
    refusal(error).unwrap()
}

#[cfg(test)]
fn applied(recurrence: &Recurrence, event: &RecurrenceEvent) -> Recurrence {
    Recurrence::apply(Some(recurrence.clone()), event).unwrap()
}

#[cfg(test)]
impl Dated {
    fn take(&mut self, event: Result<RecurrenceEvent, RecurrenceError>) -> Result<(), Refusal> {
        let event = event.map_err(refused)?;
        self.recurrence = applied(&self.recurrence, &event);
        Ok(())
    }
}

#[cfg(test)]
impl Subject for Dated {
    type Entry = EntryId;

    fn entry(&mut self) -> EntryId {
        EntryId::from(Uuid::now_v7())
    }

    fn standing(&self) -> Standing<EntryId> {
        self.recurrence.occurrence(self.period).unwrap().standing()
    }

    fn confirm(&mut self, entry: EntryId) -> Result<(), Refusal> {
        let decided = self.recurrence.confirm(self.period, entry);
        decided.transpose().map_or(Ok(()), |event| self.take(event))
    }

    fn void(&mut self, entry: EntryId) -> Result<(), Refusal> {
        self.take(self.recurrence.void_entry(self.period, entry))
    }

    fn skip(&mut self) -> Result<(), Refusal> {
        self.take(self.recurrence.skip(self.period))
    }

    fn undo_skip(&mut self) -> Result<(), Refusal> {
        let today = day("2027-03-01");
        self.take(self.recurrence.undo_skip(self.period, today))
    }

    fn adjust(&mut self) -> Result<(), Refusal> {
        let moved = Adjustment::new(None, Some(day("2027-03-07"))).unwrap();
        self.take(self.recurrence.adjust(self.period, moved))
    }
}

#[test]
fn an_overdue_occurrence_keeps_the_rules_of_every_occurrence() {
    let mut subject = Dated {
        recurrence: late(Reach::FromStart),
        period: period("2027-01"),
    };

    assert_eq!(check(&mut subject), Ok(()));
}

#[test]
fn an_occurrence_to_come_keeps_the_rules_of_every_occurrence() {
    let mut subject = Dated {
        recurrence: late(Reach::FromToday),
        period: period("2027-09"),
    };

    assert_eq!(check(&mut subject), Ok(()));
}

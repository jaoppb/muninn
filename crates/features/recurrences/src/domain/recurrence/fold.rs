//! How the events of a recurrence fold into it.

use muninn_core::event_store::Aggregate;

use super::anchor::kept_before;
use super::ledger::Ledger;
use super::{Origin, Recurrence, RecurrenceError};
use crate::domain::occurrence::Record;
use crate::domain::{Occurrence, RecurrenceEvent, RecurrenceId, Version};

/// Applies an event about occurrences to what is kept about them.
fn settled(ledger: &mut Ledger, event: &RecurrenceEvent) -> Result<(), RecurrenceError> {
    match *event {
        RecurrenceEvent::OccurrenceConfirmed { occurrence, entry } => {
            let date = occurrence.date();
            ledger.turn(occurrence.period(), |record| record.confirmed(entry, date))
        }
        RecurrenceEvent::OccurrenceEntryVoided { period, entry } => {
            ledger.turn(period, |record| record.voided(entry))
        }
        RecurrenceEvent::OccurrenceSkipUndone { period, .. } => {
            ledger.turn(period, Record::unskipped)
        }
        RecurrenceEvent::OccurrencesSkipped(ref skipped) => skipped_all(ledger, skipped),
        ref adjusting => adjusted(ledger, adjusting),
    }
}

/// Applies an event about the adjustment of an occurrence.
fn adjusted(ledger: &mut Ledger, event: &RecurrenceEvent) -> Result<(), RecurrenceError> {
    match *event {
        RecurrenceEvent::OccurrenceAdjusted { period, adjustment } => {
            ledger.turn(period, |record| record.adjusted(Some(adjustment)))
        }
        RecurrenceEvent::OccurrenceAdjustmentRemoved(period) => {
            ledger.turn(period, |record| record.adjusted(None))
        }
        _ => Ok(()),
    }
}

fn skipped_all(ledger: &mut Ledger, skipped: &[Occurrence]) -> Result<(), RecurrenceError> {
    let mut all = skipped.iter();
    all.try_for_each(|found| ledger.turn(found.period(), |record| record.skipped(found.date())))
}

impl Recurrence {
    fn changed(mut self, event: &RecurrenceEvent) -> Result<Self, RecurrenceError> {
        match event {
            RecurrenceEvent::Declared { .. } => return Err(RecurrenceError::DeclaredTwice),
            RecurrenceEvent::Edited(version) => self.replace(version),
            RecurrenceEvent::Paused(day) => self.breaks.pause(*day),
            RecurrenceEvent::Resumed(day) => self.breaks.resume(*day),
            RecurrenceEvent::Ended(day) => self.breaks.end(*day),
            occurrence => self.kept(occurrence)?,
        }
        Ok(self)
    }

    /// Applies an event about occurrences.
    fn kept(&mut self, event: &RecurrenceEvent) -> Result<(), RecurrenceError> {
        settled(&mut self.ledger, event)
    }

    fn replace(&mut self, version: &Version) {
        let kept = kept_before(&self.versions.0, version.span().from()).len();
        self.versions.0.truncate(kept);
        self.versions.0.push(version.clone());
    }

    /// The recurrence a history starts with.
    fn first(event: &RecurrenceEvent) -> Result<Self, RecurrenceError> {
        match event {
            RecurrenceEvent::Declared {
                version,
                day,
                reach,
            } => Ok(Self::declared(version.clone(), Origin::new(*day, *reach))),
            _ => Err(RecurrenceError::Undeclared),
        }
    }
}

impl Aggregate for Recurrence {
    type Identity = RecurrenceId;
    type Event = RecurrenceEvent;
    type Error = RecurrenceError;

    const STREAM_TYPE: &str = "recurrences.recurrence";

    fn apply(state: Option<Self>, event: &Self::Event) -> Result<Self, Self::Error> {
        match (state, event) {
            (None, event) => Self::first(event),
            (Some(recurrence), event) => recurrence.changed(event),
        }
    }
}

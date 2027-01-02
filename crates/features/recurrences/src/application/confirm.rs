//! Confirming an occurrence as an entry, and what voiding that entry does to it.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{ExpectedVersion, NonEmpty, Part};

use super::changes::Happening;
use super::{
    Entries as _, EntryDraft, OccurrenceChange, OccurrenceView, RecurrenceBook,
    RecurrenceBookPorts, RecurrenceRefusal, RecurrenceRequest, Recurrences as _, VoidedEntry,
    WriteError,
};
use crate::domain::{EntryId, RecurrenceError, RecurrenceEvent, RecurrenceProfile};

/// An occurrence about to be confirmed by an entry.
struct Confirming {
    current: RecurrenceProfile,
    event: RecurrenceEvent,
    entry: EntryId,
    today: CalendarDate,
}

/// The recurrence that has an occurrence confirmed by `entry`.
fn confirmed_by(profiles: Vec<RecurrenceProfile>, entry: EntryId) -> Option<RecurrenceProfile> {
    let mut profiles = profiles.into_iter();
    profiles.find(|profile| profile.recurrence().confirmed_by(entry).is_some())
}

impl<P: RecurrenceBookPorts> RecurrenceBook<P> {
    /// Confirms an occurrence as the entry `entry`, an id the person chose: the entry is
    /// registered with the occurrence's value and date, in the same transaction. Asking again
    /// with the same id changes nothing and gives the occurrence.
    ///
    /// # Errors
    ///
    /// When there is no such occurrence, it is confirmed by another entry or skipped, its
    /// recurrence changed meanwhile, the id of the entry is taken or the entry is refused.
    pub async fn confirm(
        &self,
        change: OccurrenceChange,
        entry: EntryId,
    ) -> Result<OccurrenceView, RecurrenceRefusal> {
        let current = self.profile(change.change().request().key()).await?;
        let today = self.day_of(&current).await?;
        let decided = current.recurrence().confirm(change.period(), entry)?;
        let confirming = |event| Confirming {
            current: current.clone(),
            event,
            entry,
            today,
        };
        let profile = match decided.map(confirming) {
            Some(confirming) => self.register(change, confirming).await?,
            None => current,
        };
        Ok(OccurrenceView::seen_on(&profile, change.period(), today)?)
    }

    async fn register(
        &self,
        change: OccurrenceChange,
        confirming: Confirming,
    ) -> Result<RecurrenceProfile, RecurrenceRefusal> {
        let Confirming {
            current,
            event,
            entry,
            today,
        } = confirming;
        let seen = change.change().seen();
        let unchanged = current.version() == seen;
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        let request = change.change().request();
        let view = OccurrenceView::seen_on(&current, change.period(), today)?;
        let draft = EntryDraft::confirming(request, entry, &view);
        let happening = Happening::new(current, NonEmpty::new(event));
        let profile = happening.after()?;
        let write = self.change(request, happening.into_events());
        let part = self
            .store()
            .stage(write.expecting(ExpectedVersion::Exact(seen)))?;
        self.outside().entries().register(draft, part).await?;
        Ok(profile)
    }

    /// What has to be appended with the void of an entry: the event that puts the occurrence
    /// it confirms back to pending, staged. `None` when the entry confirms no occurrence.
    ///
    /// # Errors
    ///
    /// When a store fails.
    pub async fn entry_voided(
        &self,
        voided: VoidedEntry,
    ) -> Result<Option<Part>, RecurrenceRefusal> {
        let profiles = self.store().all(voided.owner()).await?;
        let found = confirmed_by(profiles, voided.entry());
        found
            .map(|profile| self.pending_again(voided, &profile))
            .transpose()
    }

    fn pending_again(
        &self,
        voided: VoidedEntry,
        profile: &RecurrenceProfile,
    ) -> Result<Part, RecurrenceRefusal> {
        let recurrence = profile.recurrence();
        let period = recurrence.confirmed_by(voided.entry());
        let period = period.ok_or(RecurrenceError::OccurrenceNotConfirmed)?;
        let event = recurrence.void_entry(period, voided.entry())?;
        let request = RecurrenceRequest::new(profile.key(), voided.correlation());
        let write = self.change(request, NonEmpty::new(event));
        let expected = ExpectedVersion::Exact(profile.version());
        Ok(self.store().stage(write.expecting(expected))?)
    }
}

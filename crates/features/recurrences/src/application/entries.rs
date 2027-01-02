//! The entries that confirming an occurrence registers, which another slice keeps.

use std::future::Future;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{Cause, Part};

use super::{OccurrenceView, PortError, RecurrenceRefusal, RecurrenceRequest, WriteError};
use crate::domain::{EntryId, Terms};

/// The entry one occurrence registers.
#[derive(Debug, Clone)]
pub struct EntryDraft {
    request: RecurrenceRequest,
    entry: EntryId,
    terms: Terms,
    date: CalendarDate,
}

impl EntryDraft {
    /// The entry `entry` that confirming the occurrence of `view` registers.
    pub(super) fn confirming(
        request: RecurrenceRequest,
        entry: EntryId,
        view: &OccurrenceView,
    ) -> Self {
        Self {
            request,
            entry,
            terms: view.terms().clone(),
            date: view.kept().date(),
        }
    }

    /// Who asks, about which recurrence, in which request.
    #[must_use]
    pub const fn request(&self) -> RecurrenceRequest {
        self.request
    }

    /// The id the person gave the entry.
    #[must_use]
    pub const fn entry(&self) -> EntryId {
        self.entry
    }

    /// Its value, payment, note and tags.
    #[must_use]
    pub const fn terms(&self) -> &Terms {
        &self.terms
    }

    /// Its date.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }
}

/// Why an occurrence was not confirmed.
#[derive(Debug, thiserror::Error)]
pub enum ConfirmError {
    /// The id of the entry is in use, also by a voided entry.
    #[error("the id of the entry is taken")]
    IdTaken,
    /// The recurrence changed before both were written.
    #[error("the recurrence changed meanwhile")]
    Stale,
    /// The rules of entries refuse this one. The cause says how to answer.
    #[error("the entry is refused")]
    Refused(#[source] Cause),
    /// A store.
    #[error(transparent)]
    Port(#[from] PortError),
}

impl From<ConfirmError> for RecurrenceRefusal {
    fn from(error: ConfirmError) -> Self {
        match error {
            ConfirmError::IdTaken => Self::EntryTaken,
            ConfirmError::Stale => Self::Write(WriteError::Stale),
            ConfirmError::Refused(cause) => Self::Entry(cause),
            ConfirmError::Port(error) => Self::Port(error),
        }
    }
}

/// The entries of every person.
pub trait Entries: Send + Sync {
    /// Registers the entry of `draft` and appends `occurrence`, the staged event of the
    /// recurrence that says it is confirmed, in one transaction: both are written or neither.
    fn register(
        &self,
        draft: EntryDraft,
        occurrence: Part,
    ) -> impl Future<Output = Result<(), ConfirmError>> + Send;
}

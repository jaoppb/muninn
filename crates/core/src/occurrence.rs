//! An occurrence: one expected payment, pending until the person confirms or skips it.
//!
//! The rules are the same whatever gives the occurrence, a recurrence or a loan, so they live
//! here and each slice stores only what happened.

use crate::calendar::CalendarDate;

/// Where an occurrence stands. `E` names the entry that confirms it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State<E> {
    /// Nothing was registered for it yet.
    Pending,
    /// The person confirmed it, which registered this entry.
    Confirmed(E),
    /// The person said it will not happen.
    Skipped,
}

/// Whether an entry was ever registered for an occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum History {
    /// None was.
    #[default]
    NoEntry,
    /// One was, whether it was voided or not.
    HadEntry,
}

/// Why an occurrence refuses a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// Another entry confirms it.
    #[error("the occurrence is confirmed")]
    Confirmed,
    /// It was skipped.
    #[error("the occurrence is skipped")]
    Skipped,
    /// It is not skipped, so there is no skip to undo.
    #[error("the occurrence is not skipped")]
    NotSkipped,
    /// This entry does not confirm it.
    #[error("the entry does not confirm the occurrence")]
    NotConfirmed,
}

/// What a confirmation does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmation<E> {
    /// The occurrence becomes confirmed by the entry.
    New(Standing<E>),
    /// The same entry already confirms it: nothing is to be written.
    Repeated,
}

/// The state of an occurrence and whether it ever had an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing<E> {
    state: State<E>,
    history: History,
}

impl<E> Default for Standing<E> {
    fn default() -> Self {
        Self::pending()
    }
}

impl<E> Standing<E> {
    /// An occurrence nothing happened to.
    #[must_use]
    pub const fn pending() -> Self {
        Self {
            state: State::Pending,
            history: History::NoEntry,
        }
    }

    /// Where it stands.
    #[must_use]
    pub const fn state(&self) -> &State<E> {
        &self.state
    }

    /// Whether nothing is registered for it and it was not skipped.
    #[must_use]
    pub const fn is_pending(&self) -> bool {
        matches!(self.state, State::Pending)
    }

    /// Whether an entry was ever registered for it, voided or not.
    #[must_use]
    pub const fn had_entry(&self) -> bool {
        matches!(self.history, History::HadEntry)
    }

    /// Whether it is still pending after its day: `date` is its date, or the adjusted one, and
    /// `today` the person's day. It is overdue from the midnight that ends its date.
    #[must_use]
    pub fn is_overdue(&self, date: CalendarDate, today: CalendarDate) -> bool {
        self.is_pending() && date < today
    }

    fn turned(self, state: State<E>) -> Self {
        Self {
            state,
            history: self.history,
        }
    }

    const fn refusal(&self) -> Option<Refusal> {
        match self.state {
            State::Pending => None,
            State::Confirmed(_) => Some(Refusal::Confirmed),
            State::Skipped => Some(Refusal::Skipped),
        }
    }

    /// Whether it can be adjusted: only while pending.
    ///
    /// # Errors
    ///
    /// [`Refusal::Confirmed`] or [`Refusal::Skipped`].
    pub const fn adjustable(&self) -> Result<(), Refusal> {
        match self.refusal() {
            Some(refusal) => Err(refusal),
            None => Ok(()),
        }
    }

    /// The occurrence skipped.
    ///
    /// # Errors
    ///
    /// [`Refusal::Confirmed`] or [`Refusal::Skipped`].
    pub fn skip(self) -> Result<Self, Refusal> {
        self.adjustable()?;
        Ok(self.turned(State::Skipped))
    }

    /// The occurrence pending again after a skip.
    ///
    /// # Errors
    ///
    /// [`Refusal::NotSkipped`].
    pub fn undo_skip(self) -> Result<Self, Refusal> {
        let skipped = matches!(self.state, State::Skipped);
        skipped.then_some(()).ok_or(Refusal::NotSkipped)?;
        Ok(self.turned(State::Pending))
    }
}

impl<E: Copy + PartialEq> Standing<E> {
    /// What confirming it with `entry` does. The same entry again changes nothing.
    ///
    /// # Errors
    ///
    /// [`Refusal::Confirmed`] when another entry confirms it, or [`Refusal::Skipped`].
    pub fn confirm(self, entry: E) -> Result<Confirmation<E>, Refusal> {
        let repeated = self.state == State::Confirmed(entry);
        let new = Self {
            state: State::Confirmed(entry),
            history: History::HadEntry,
        };
        let outcome = self.adjustable().map(|()| Confirmation::New(new));
        outcome.or_else(|refusal| repeated.then_some(Confirmation::Repeated).ok_or(refusal))
    }

    /// The occurrence pending again because `entry`, which confirmed it, was voided. It stays
    /// known to have had an entry.
    ///
    /// # Errors
    ///
    /// [`Refusal::NotConfirmed`] when `entry` is not the one that confirms it.
    pub fn void(self, entry: E) -> Result<Self, Refusal> {
        let confirmed = self.state == State::Confirmed(entry);
        confirmed.then_some(()).ok_or(Refusal::NotConfirmed)?;
        Ok(self.turned(State::Pending))
    }
}

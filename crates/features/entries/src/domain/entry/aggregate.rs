//! The entry aggregate: registered, amended any number of times, voided once.

use muninn_core::event_store::Aggregate;

use super::{EntryDetails, EntryId, EntryKind};

/// Whether an entry counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryState {
    /// It does.
    Active,
    /// It was voided: it keeps its values and counts nowhere. There is no way back.
    Voided,
}

/// What happened to an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryEvent<K: EntryKind> {
    /// The entry came to exist.
    Registered(EntryDetails<K>),
    /// Its values were replaced.
    Amended(EntryDetails<K>),
    /// It stopped counting.
    Voided,
}

/// A history that cannot be folded, or a change the state refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum EntryError {
    /// Something happened before the registration.
    #[error("it was never registered")]
    Unregistered,
    /// A second registration.
    #[error("it already exists")]
    RegisteredTwice,
    /// Changing a voided entry.
    #[error("it is voided")]
    Voided,
}

/// An entry as folded from its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<K: EntryKind> {
    details: EntryDetails<K>,
    state: EntryState,
}

impl<K: EntryKind> Entry<K> {
    /// An entry that was just registered.
    #[must_use]
    pub const fn new(details: EntryDetails<K>) -> Self {
        Self {
            details,
            state: EntryState::Active,
        }
    }

    /// Its values, the last ones if it is voided.
    #[must_use]
    pub const fn details(&self) -> &EntryDetails<K> {
        &self.details
    }

    /// Whether it is voided.
    #[must_use]
    pub const fn state(&self) -> EntryState {
        self.state
    }

    /// The event that gives it `details`, or none when it has them already.
    ///
    /// # Errors
    ///
    /// [`EntryError::Voided`].
    pub fn amend(&self, details: EntryDetails<K>) -> Result<Option<EntryEvent<K>>, EntryError> {
        self.ensure_active()?;
        let changed = self.details != details;
        Ok(changed.then_some(EntryEvent::Amended(details)))
    }

    /// The event that voids it.
    ///
    /// # Errors
    ///
    /// [`EntryError::Voided`].
    pub fn void(&self) -> Result<EntryEvent<K>, EntryError> {
        self.ensure_active()?;
        Ok(EntryEvent::Voided)
    }

    /// This entry after `event`.
    ///
    /// # Errors
    ///
    /// [`EntryError`] when `event` cannot follow.
    pub fn after(self, event: &EntryEvent<K>) -> Result<Self, EntryError> {
        match event {
            EntryEvent::Registered(_) => Err(EntryError::RegisteredTwice),
            EntryEvent::Amended(details) => self.replaced(details.clone()),
            EntryEvent::Voided => self.voided(),
        }
    }

    fn replaced(mut self, details: EntryDetails<K>) -> Result<Self, EntryError> {
        self.ensure_active()?;
        self.details = details;
        Ok(self)
    }

    fn voided(mut self) -> Result<Self, EntryError> {
        self.ensure_active()?;
        self.state = EntryState::Voided;
        Ok(self)
    }

    fn ensure_active(&self) -> Result<(), EntryError> {
        (self.state == EntryState::Active)
            .then_some(())
            .ok_or(EntryError::Voided)
    }
}

impl<K: EntryKind> Aggregate for Entry<K> {
    type Identity = EntryId;
    type Event = EntryEvent<K>;
    type Error = EntryError;

    const STREAM_TYPE: &'static str = K::STREAM_TYPE;

    fn apply(state: Option<Self>, event: &EntryEvent<K>) -> Result<Self, EntryError> {
        match (state, event) {
            (None, EntryEvent::Registered(details)) => Ok(Self::new(details.clone())),
            (None, _) => Err(EntryError::Unregistered),
            (Some(entry), _) => entry.after(event),
        }
    }
}

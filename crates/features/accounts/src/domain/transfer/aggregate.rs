//! The transfer aggregate: registered, amended any number of times, voided once.

use muninn_core::event_store::Aggregate;

use super::{TransferDetails, TransferId};

/// Whether a transfer counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferState {
    /// It does.
    Active,
    /// It was voided: it keeps its values and moves nothing. There is no way back.
    Voided,
}

/// What happened to a transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferEvent {
    /// The transfer came to exist.
    Registered(TransferDetails),
    /// Its values were replaced.
    Amended(TransferDetails),
    /// It stopped counting.
    Voided,
}

/// A history that cannot be folded, or a change the state refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransferError {
    /// Something happened before the registration.
    #[error("it was never registered")]
    Unregistered,
    /// A second registration.
    #[error("it already exists")]
    RegisteredTwice,
    /// Changing a voided transfer.
    #[error("it is voided")]
    Voided,
}

/// A transfer as folded from its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    details: TransferDetails,
    state: TransferState,
}

impl Transfer {
    /// A transfer that was just registered.
    #[must_use]
    pub const fn new(details: TransferDetails) -> Self {
        Self {
            details,
            state: TransferState::Active,
        }
    }

    /// Its values, the last ones if it is voided.
    #[must_use]
    pub const fn details(&self) -> &TransferDetails {
        &self.details
    }

    /// Whether it is voided.
    #[must_use]
    pub const fn state(&self) -> TransferState {
        self.state
    }

    /// The event that gives it `details`, or none when it has them already.
    ///
    /// # Errors
    ///
    /// [`TransferError::Voided`].
    pub fn amend(&self, details: TransferDetails) -> Result<Option<TransferEvent>, TransferError> {
        self.ensure_active()?;
        let changed = self.details != details;
        Ok(changed.then_some(TransferEvent::Amended(details)))
    }

    /// The event that voids it.
    ///
    /// # Errors
    ///
    /// [`TransferError::Voided`].
    pub fn void(&self) -> Result<TransferEvent, TransferError> {
        self.ensure_active()?;
        Ok(TransferEvent::Voided)
    }

    /// This transfer after `event`.
    ///
    /// # Errors
    ///
    /// [`TransferError`] when `event` cannot follow.
    pub fn after(mut self, event: &TransferEvent) -> Result<Self, TransferError> {
        self.ensure_active()?;
        match event {
            TransferEvent::Registered(_) => return Err(TransferError::RegisteredTwice),
            TransferEvent::Amended(details) => self.details = details.clone(),
            TransferEvent::Voided => self.state = TransferState::Voided,
        }
        Ok(self)
    }

    fn ensure_active(&self) -> Result<(), TransferError> {
        (self.state == TransferState::Active)
            .then_some(())
            .ok_or(TransferError::Voided)
    }
}

impl Aggregate for Transfer {
    type Identity = TransferId;
    type Event = TransferEvent;
    type Error = TransferError;

    const STREAM_TYPE: &'static str = "accounts.transfer";

    fn apply(state: Option<Self>, event: &TransferEvent) -> Result<Self, TransferError> {
        match (state, event) {
            (None, TransferEvent::Registered(details)) => Ok(Self::new(details.clone())),
            (None, _) => Err(TransferError::Unregistered),
            (Some(transfer), _) => transfer.after(event),
        }
    }
}

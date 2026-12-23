//! The credit card aggregate. What it owes is not part of it.

use muninn_core::event_store::Aggregate;

use super::{CardDetails, CreditCardId};

/// Whether a card accepts changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardState {
    /// It does.
    Open,
    /// It only keeps its history. There is no way back.
    Archived,
}

/// What happened to a credit card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardEvent {
    /// The card came to exist.
    Registered(CardDetails),
    /// Its editable values were replaced by these.
    Edited(CardDetails),
    /// It was closed to changes.
    Archived,
}

/// A history that cannot be folded, or a change the card refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CardError {
    /// Something happened before the registration.
    #[error("the card was never registered")]
    Unregistered,
    /// A second registration.
    #[error("the card is already registered")]
    RegisteredTwice,
    /// A change to an archived card.
    #[error("the card is archived")]
    Archived,
    /// The currency of a card never changes.
    #[error("the card has another currency")]
    CurrencyMismatch,
}

/// A credit card as folded from its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditCard {
    details: CardDetails,
    state: CardState,
}

impl CreditCard {
    /// A card that was just registered.
    #[must_use]
    pub const fn new(details: CardDetails) -> Self {
        Self {
            details,
            state: CardState::Open,
        }
    }

    /// What the person set on it.
    #[must_use]
    pub const fn details(&self) -> &CardDetails {
        &self.details
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn state(&self) -> CardState {
        self.state
    }

    const fn open(&self) -> Result<(), CardError> {
        match self.state {
            CardState::Open => Ok(()),
            CardState::Archived => Err(CardError::Archived),
        }
    }

    fn same_currency(&self, details: &CardDetails) -> Result<(), CardError> {
        let held = self.details.limit().money().currency();
        (held == details.limit().money().currency())
            .then_some(())
            .ok_or(CardError::CurrencyMismatch)
    }

    /// The event that replaces the editable values, or `None` when they are these.
    ///
    /// # Errors
    ///
    /// [`CardError::Archived`] and [`CardError::CurrencyMismatch`].
    pub fn edit(&self, details: CardDetails) -> Result<Option<CardEvent>, CardError> {
        self.open()?;
        self.same_currency(&details)?;
        let changed = (self.details != details).then_some(details);
        Ok(changed.map(CardEvent::Edited))
    }

    /// The event that archives the card.
    ///
    /// # Errors
    ///
    /// [`CardError::Archived`].
    pub fn archive(&self) -> Result<CardEvent, CardError> {
        self.open()?;
        Ok(CardEvent::Archived)
    }

    fn replace(&mut self, details: &CardDetails) -> Result<(), CardError> {
        self.same_currency(details)?;
        self.details = details.clone();
        Ok(())
    }

    /// This card after `event`.
    ///
    /// # Errors
    ///
    /// [`CardError`] when `event` cannot follow.
    pub fn after(mut self, event: &CardEvent) -> Result<Self, CardError> {
        self.open()?;
        match event {
            CardEvent::Registered(_) => return Err(CardError::RegisteredTwice),
            CardEvent::Edited(details) => self.replace(details)?,
            CardEvent::Archived => self.state = CardState::Archived,
        }
        Ok(self)
    }
}

impl Aggregate for CreditCard {
    type Identity = CreditCardId;
    type Event = CardEvent;
    type Error = CardError;

    const STREAM_TYPE: &'static str = "cards.credit_card";

    fn apply(state: Option<Self>, event: &CardEvent) -> Result<Self, CardError> {
        match (state, event) {
            (None, CardEvent::Registered(details)) => Ok(Self::new(details.clone())),
            (None, _) => Err(CardError::Unregistered),
            (Some(card), _) => card.after(event),
        }
    }
}

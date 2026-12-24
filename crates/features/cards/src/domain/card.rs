//! The credit card aggregate. What it owes is not part of it.

use muninn_core::event_store::Aggregate;
use muninn_core::icon::Icon;

use super::{CardDetails, CreditCardId};

/// Whether a card accepts changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardState {
    /// It does.
    Open,
    /// It only keeps its history. There is no way back.
    Archived,
}

/// What a card is registered with: its editable values and its icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registration {
    details: CardDetails,
    icon: Option<Icon>,
}

/// A registration with no icon.
impl From<CardDetails> for Registration {
    fn from(details: CardDetails) -> Self {
        Self {
            details,
            icon: None,
        }
    }
}

impl Registration {
    /// The same card drawn as `icon`, or as the default of its kind.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.icon = icon;
        self
    }

    /// Its editable values.
    #[must_use]
    pub const fn details(&self) -> &CardDetails {
        &self.details
    }

    /// The icon picked for it.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.icon
    }
}

/// What happened to a credit card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardEvent {
    /// The card came to exist.
    Registered(Registration),
    /// Its editable values were replaced by these.
    Edited(CardDetails),
    /// It was closed to changes.
    Archived,
    /// It was given another icon, or none.
    IconChanged(Option<Icon>),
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
    icon: Option<Icon>,
    state: CardState,
}

impl CreditCard {
    /// A card that was just registered.
    #[must_use]
    pub const fn new(details: CardDetails) -> Self {
        Self {
            details,
            icon: None,
            state: CardState::Open,
        }
    }

    /// The card a registration gives.
    #[must_use]
    pub fn registered(registration: &Registration) -> Self {
        Self::new(registration.details.clone()).drawn(registration.icon)
    }

    /// The same card drawn as `icon`.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.icon = icon;
        self
    }

    /// The icon picked for it.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.icon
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

    /// The event that changes the icon, or `None` when it has this one. An archived card
    /// changes its icon too.
    #[must_use]
    pub fn change_icon(&self, icon: Option<Icon>) -> Option<CardEvent> {
        (self.icon != icon).then_some(CardEvent::IconChanged(icon))
    }

    /// An archived card takes a new icon and nothing else.
    const fn accepts(&self, event: &CardEvent) -> Result<(), CardError> {
        match event {
            CardEvent::IconChanged(_) => Ok(()),
            _ => self.open(),
        }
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
        self.accepts(event)?;
        match event {
            CardEvent::Registered(_) => return Err(CardError::RegisteredTwice),
            CardEvent::Edited(details) => self.replace(details)?,
            CardEvent::Archived => self.state = CardState::Archived,
            CardEvent::IconChanged(icon) => self.icon = *icon,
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
            (None, CardEvent::Registered(registration)) => Ok(Self::registered(registration)),
            (None, _) => Err(CardError::Unregistered),
            (Some(card), _) => card.after(event),
        }
    }
}

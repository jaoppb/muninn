//! The credit card aggregate. What it owes is not part of it.

use muninn_core::color::Color;
use muninn_core::event_store::Aggregate;
use muninn_core::icon::Icon;
use muninn_core::look::Look;
use muninn_core::money::InstallmentRefund;

use super::{CardDetails, CardError, CardEvent, CreditCardId, Registration, Revision};

/// Whether a card accepts changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardState {
    /// It does.
    Open,
    /// It only keeps its history. There is no way back.
    Archived,
}

/// A credit card as folded from its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditCard {
    details: CardDetails,
    look: Look,
    state: CardState,
    refunds: InstallmentRefund,
}

impl CreditCard {
    /// A card that was just registered.
    #[must_use]
    pub const fn new(details: CardDetails) -> Self {
        Self {
            details,
            look: Look::EMPTY,
            state: CardState::Open,
            refunds: InstallmentRefund::Credit,
        }
    }

    /// The card a registration gives.
    #[must_use]
    pub fn registered(registration: &Registration) -> Self {
        let card = Self::new(registration.details().clone()).looking(registration.look());
        card.refunding(registration.installment_refund())
    }

    /// The same card refunding installments by `rule`.
    #[must_use]
    pub const fn refunding(mut self, rule: InstallmentRefund) -> Self {
        self.refunds = rule;
        self
    }

    /// What a refund does to the installments of its purchases, unless the refund says.
    #[must_use]
    pub const fn installment_refund(&self) -> InstallmentRefund {
        self.refunds
    }

    /// The same card drawn as `icon`.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.look = self.look.drawn(icon);
        self
    }

    /// The icon picked for it.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.look.icon()
    }

    /// The same card in `color`, or in none.
    #[must_use]
    pub const fn tinted(mut self, color: Option<Color>) -> Self {
        self.look = self.look.tinted(color);
        self
    }

    /// The color picked for it.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.look.color()
    }

    /// The icon and color picked for it.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.look
    }

    const fn looking(mut self, look: Look) -> Self {
        self.look = look;
        self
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
        Ok(changed.map(|details| CardEvent::Edited(Revision::new(details))))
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
        (self.look.icon() != icon).then_some(CardEvent::IconChanged(icon))
    }

    /// The event that changes the color, or `None` when it has this one. An archived card
    /// changes its color too.
    #[must_use]
    pub fn change_color(&self, color: Option<Color>) -> Option<CardEvent> {
        (self.look.color() != color).then_some(CardEvent::ColorChanged(color))
    }

    /// The event that changes the installment refund rule, or `None` when it has this one.
    ///
    /// # Errors
    ///
    /// [`CardError::Archived`].
    pub fn change_installment_refund(
        &self,
        rule: InstallmentRefund,
    ) -> Result<Option<CardEvent>, CardError> {
        self.open()?;
        let changed = (self.refunds != rule).then_some(rule);
        Ok(changed.map(CardEvent::InstallmentRefundChanged))
    }

    /// An archived card takes a new icon and nothing else.
    const fn accepts(&self, event: &CardEvent) -> Result<(), CardError> {
        match event {
            CardEvent::IconChanged(_) | CardEvent::ColorChanged(_) => Ok(()),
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
            CardEvent::Edited(revision) => self.replace(revision.details())?,
            CardEvent::Archived => self.state = CardState::Archived,
            CardEvent::IconChanged(icon) => self.look = self.look.drawn(*icon),
            CardEvent::ColorChanged(color) => self.look = self.look.tinted(*color),
            CardEvent::InstallmentRefundChanged(rule) => self.refunds = *rule,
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

//! What happens to a credit card, and what it refuses.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::money::InstallmentRefund;

use super::{CardDetails, Registration};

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
    /// It got another color, or none.
    ColorChanged(Option<Color>),
    /// Refunds of its installment purchases follow another rule from now on.
    InstallmentRefundChanged(InstallmentRefund),
}

impl CardEvent {
    /// Since when a card is archived once this happened at `happened`, having been since `before`.
    #[must_use]
    pub const fn archival(&self, before: Option<Instant>, happened: Instant) -> Option<Instant> {
        match self {
            Self::Archived => Some(happened),
            _ => before,
        }
    }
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

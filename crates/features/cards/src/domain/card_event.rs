//! What happens to a credit card, and what it refuses.

use muninn_core::calendar::{CalendarDate, Instant};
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
    Edited(Revision),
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
    /// The same event stating that it was made on `day`, the person's today. Only an edit keeps
    /// it.
    #[must_use]
    pub fn dated(self, day: CalendarDate) -> Self {
        match self {
            Self::Edited(revision) => Self::Edited(revision.dated(day)),
            other => other,
        }
    }

    /// Since when a card is archived once this happened at `happened`, having been since `before`.
    #[must_use]
    pub const fn archival(&self, before: Option<Instant>, happened: Instant) -> Option<Instant> {
        match self {
            Self::Archived => Some(happened),
            _ => before,
        }
    }
}

/// The values an edit gives a card, and the day it was made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    details: CardDetails,
    day: Option<CalendarDate>,
}

impl Revision {
    /// `details`, on a day not stated.
    #[must_use]
    pub const fn new(details: CardDetails) -> Self {
        Self { details, day: None }
    }

    /// The same edit made on `day`.
    #[must_use]
    pub const fn dated(mut self, day: CalendarDate) -> Self {
        self.day = Some(day);
        self
    }

    /// The values.
    #[must_use]
    pub const fn details(&self) -> &CardDetails {
        &self.details
    }

    /// The day as stated.
    #[must_use]
    pub const fn stated_day(&self) -> Option<CalendarDate> {
        self.day
    }

    /// The day it was made. An edit recorded before days were stated happened on the UTC day of
    /// its instant.
    #[must_use]
    pub fn day(&self, happened: Instant) -> CalendarDate {
        self.day.unwrap_or_else(|| happened.utc_date())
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

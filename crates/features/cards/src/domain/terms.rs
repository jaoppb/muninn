//! What a card is registered with: its limit and the days of its statement cycle.

use muninn_core::money::Money;

use super::{CardBank, CardLabels, CardName};

/// Not an amount above zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the limit is not above zero")]
pub struct InvalidLimit;

/// Not a day from 1 to 31.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a day of the month")]
pub struct InvalidDay;

/// How much the card may owe. Its currency is the card's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreditLimit(Money);

impl CreditLimit {
    /// `amount` as a limit.
    ///
    /// # Errors
    ///
    /// Unless it is above zero.
    pub fn new(amount: Money) -> Result<Self, InvalidLimit> {
        (amount.minor_units() > 0)
            .then_some(Self(amount))
            .ok_or(InvalidLimit)
    }

    /// The amount.
    #[must_use]
    pub const fn money(self) -> Money {
        self.0
    }
}

/// A day of the month. In a month that lacks it, it means the month's last day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayOfMonth(u8);

impl DayOfMonth {
    /// `day` of the month.
    ///
    /// # Errors
    ///
    /// Unless it is from 1 to 31.
    pub fn new(day: i64) -> Result<Self, InvalidDay> {
        let day = u8::try_from(day).map_err(|_| InvalidDay)?;
        (1..=31)
            .contains(&day)
            .then_some(Self(day))
            .ok_or(InvalidDay)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// When a statement closes and when it is due, as nominal days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle {
    closing: DayOfMonth,
    due: DayOfMonth,
}

impl Cycle {
    /// Closing on `closing` and due on `due`.
    #[must_use]
    pub const fn new(closing: DayOfMonth, due: DayOfMonth) -> Self {
        Self { closing, due }
    }

    /// The closing day.
    #[must_use]
    pub const fn closing(&self) -> DayOfMonth {
        self.closing
    }

    /// The due day.
    #[must_use]
    pub const fn due(&self) -> DayOfMonth {
        self.due
    }
}

/// Everything a person can set on a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardDetails {
    labels: CardLabels,
    limit: CreditLimit,
    cycle: Cycle,
}

impl CardDetails {
    /// A card with these labels, limit and days.
    #[must_use]
    pub const fn new(labels: CardLabels, limit: CreditLimit, cycle: Cycle) -> Self {
        Self {
            labels,
            limit,
            cycle,
        }
    }

    /// What the person calls it.
    #[must_use]
    pub const fn name(&self) -> &CardName {
        self.labels.name()
    }

    /// Its bank, product and last digits.
    #[must_use]
    pub const fn bank(&self) -> &CardBank {
        self.labels.bank()
    }

    /// Its limit.
    #[must_use]
    pub const fn limit(&self) -> CreditLimit {
        self.limit
    }

    /// Its closing and due days.
    #[must_use]
    pub const fn cycle(&self) -> Cycle {
        self.cycle
    }
}

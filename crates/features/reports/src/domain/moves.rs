//! Money moved between a person's own accounts.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;
use muninn_core::typed_id;

use super::AccountId;

typed_id! {
    /// The id of a transfer, which the `accounts` slice owns.
    TransferId
}

/// From which account to which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    source: AccountId,
    destination: AccountId,
}

impl Route {
    /// From `source` to `destination`.
    #[must_use]
    pub const fn new(source: AccountId, destination: AccountId) -> Self {
        Self {
            source,
            destination,
        }
    }

    /// The account it left.
    #[must_use]
    pub const fn source(&self) -> AccountId {
        self.source
    }

    /// The account it reached.
    #[must_use]
    pub const fn destination(&self) -> AccountId {
        self.destination
    }
}

/// How much moved, and on which day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Movement {
    date: CalendarDate,
    amount: Money,
}

impl Movement {
    /// `amount` on `date`.
    #[must_use]
    pub const fn new(date: CalendarDate, amount: Money) -> Self {
        Self { date, amount }
    }
}

/// A transfer dated in the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    transfer: TransferId,
    movement: Movement,
    route: Route,
}

impl Moved {
    /// `movement` along `route`.
    #[must_use]
    pub const fn new(transfer: TransferId, movement: Movement, route: Route) -> Self {
        Self {
            transfer,
            movement,
            route,
        }
    }

    /// The transfer.
    #[must_use]
    pub const fn transfer(&self) -> TransferId {
        self.transfer
    }

    /// Its day.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.movement.date
    }

    /// How much.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.movement.amount
    }

    /// Between which accounts.
    #[must_use]
    pub const fn route(&self) -> Route {
        self.route
    }
}

//! A statement as it falls due.

use muninn_core::calendar::{CalendarDate, Month};
use muninn_core::money::Money;

/// Where a statement stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// It has not closed.
    Open,
    /// Closed, with nothing paid on it.
    Closed,
    /// Closed, with something paid and something left.
    PartlyPaid,
    /// Closed, with nothing left.
    Paid,
}

/// When a statement closes and is due, and the month it is named by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dates {
    opening: CalendarDate,
    closing: CalendarDate,
    due: CalendarDate,
    month: Month,
}

impl Dates {
    /// Closing on `closing`, due on `due` and named by `month`.
    #[must_use]
    pub const fn new(closing: CalendarDate, due: CalendarDate, month: Month) -> Self {
        Self {
            opening: closing,
            closing,
            due,
            month,
        }
    }

    /// The month it is named by.
    #[must_use]
    pub const fn month(&self) -> Month {
        self.month
    }

    /// The same, taking purchases from `opening` on.
    #[must_use]
    pub const fn opening_on(mut self, opening: CalendarDate) -> Self {
        self.opening = opening;
        self
    }

    /// The first day: the closing date before it.
    #[must_use]
    pub const fn opening(&self) -> CalendarDate {
        self.opening
    }

    /// The closing date.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }

    /// The due date.
    #[must_use]
    pub const fn due(&self) -> CalendarDate {
        self.due
    }
}

/// What a statement adds up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owed {
    total: Money,
    paid: Money,
    outstanding: Money,
}

impl Owed {
    /// `total`, of which `outstanding` is left.
    #[must_use]
    pub const fn new(total: Money, outstanding: Money) -> Self {
        Self {
            total,
            paid: Money::new(0, total.currency()),
            outstanding,
        }
    }

    /// The same, with `paid` on it.
    #[must_use]
    pub const fn having_paid(mut self, paid: Money) -> Self {
        self.paid = paid;
        self
    }

    /// What was paid on it.
    #[must_use]
    pub const fn paid(&self) -> Money {
        self.paid
    }

    /// Purchases and carried line.
    #[must_use]
    pub const fn total(&self) -> Money {
        self.total
    }

    /// What is left to pay.
    #[must_use]
    pub const fn outstanding(&self) -> Money {
        self.outstanding
    }
}

/// A statement as it falls due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementDue {
    dates: Dates,
    owed: Owed,
    status: Status,
}

impl StatementDue {
    /// The statement with these.
    #[must_use]
    pub const fn new(dates: Dates, owed: Owed, status: Status) -> Self {
        Self {
            dates,
            owed,
            status,
        }
    }

    /// Its dates.
    #[must_use]
    pub const fn dates(&self) -> Dates {
        self.dates
    }

    /// Its sums.
    #[must_use]
    pub const fn owed(&self) -> Owed {
        self.owed
    }

    /// Where it stands.
    #[must_use]
    pub const fn status(&self) -> Status {
        self.status
    }
}

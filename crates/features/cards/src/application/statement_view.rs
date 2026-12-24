//! A statement as it is answered: its dates, sums and lines.

use muninn_core::calendar::{CalendarDate, Month};
use muninn_core::event_store::StreamVersion;
use muninn_core::money::Money;

use super::{StatementPurchase, StatementRefund};
use crate::domain::{Balance, Payment, StatementStatus};

/// When a statement closed or closes, when it is due and the month it is named by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementDates {
    closing: CalendarDate,
    due: CalendarDate,
    month: Month,
}

impl StatementDates {
    pub(super) const fn new(closing: CalendarDate, due: CalendarDate, month: Month) -> Self {
        Self {
            closing,
            due,
            month,
        }
    }

    /// The month the statement is named by.
    #[must_use]
    pub const fn month(&self) -> Month {
        self.month
    }

    /// The closing date, which identifies the statement.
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

/// A statement as the list shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementSummary {
    dates: StatementDates,
    status: StatementStatus,
    balance: Balance,
}

impl StatementSummary {
    pub(super) const fn new(
        dates: StatementDates,
        status: StatementStatus,
        balance: Balance,
    ) -> Self {
        Self {
            dates,
            status,
            balance,
        }
    }

    /// Its dates.
    #[must_use]
    pub const fn dates(&self) -> StatementDates {
        self.dates
    }

    /// Where it stands.
    #[must_use]
    pub const fn status(&self) -> StatementStatus {
        self.status
    }

    /// Its sums.
    #[must_use]
    pub const fn balance(&self) -> Balance {
        self.balance
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Payments(Vec<Payment>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Lined(Vec<StatementPurchase>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Refunded(Vec<StatementRefund>);

/// The installments and the refunds on a statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Bills {
    purchases: Lined,
    refunds: Refunded,
}

impl Bills {
    pub(super) const fn new(
        purchases: Vec<StatementPurchase>,
        refunds: Vec<StatementRefund>,
    ) -> Self {
        Self {
            purchases: Lined(purchases),
            refunds: Refunded(refunds),
        }
    }
}

/// What a statement receives from before it: the carried line and the credit left over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Received {
    line: Money,
    credit: Money,
}

impl Received {
    pub(super) const fn new(line: Money, credit: Money) -> Self {
        Self { line, credit }
    }
}

/// What a statement is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementLines {
    bills: Bills,
    received: Received,
    payments: Payments,
}

impl StatementLines {
    pub(super) const fn new(bills: Bills, received: Received, payments: Vec<Payment>) -> Self {
        Self {
            bills,
            received,
            payments: Payments(payments),
        }
    }

    /// The installments of purchases on it, the newest purchase first.
    #[must_use]
    pub fn purchases(&self) -> &[StatementPurchase] {
        &self.bills.purchases.0
    }

    /// The refunds on it, those of the newest purchase first.
    #[must_use]
    pub fn refunds(&self) -> &[StatementRefund] {
        &self.bills.refunds.0
    }

    /// The line carried from the statement before, zero without one.
    #[must_use]
    pub const fn carried(&self) -> Money {
        self.received.line
    }

    /// The credit left over from the statement before, zero or above.
    #[must_use]
    pub const fn carried_credit(&self) -> Money {
        self.received.credit
    }

    /// The payments of it that count, oldest first.
    #[must_use]
    pub fn payments(&self) -> &[Payment] {
        &self.payments.0
    }
}

/// The months of the statements before and after one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Neighbouring {
    previous: Month,
    next: Month,
}

impl Neighbouring {
    pub(super) const fn new(previous: Month, next: Month) -> Self {
        Self { previous, next }
    }

    /// That of the statement before.
    #[must_use]
    pub const fn previous(&self) -> Month {
        self.previous
    }

    /// That of the statement after.
    #[must_use]
    pub const fn next(&self) -> Month {
        self.next
    }
}

/// Where a statement stands among the others and in its card's history.
#[derive(Debug, Clone, Copy)]
pub(super) struct Placed {
    neighbours: Neighbouring,
    version: StreamVersion,
}

impl Placed {
    pub(super) const fn new(neighbours: Neighbouring, version: StreamVersion) -> Self {
        Self {
            neighbours,
            version,
        }
    }
}

/// One statement in full.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementView {
    summary: StatementSummary,
    lines: StatementLines,
    neighbours: Neighbouring,
    version: StreamVersion,
}

impl StatementView {
    pub(super) const fn new(
        summary: StatementSummary,
        lines: StatementLines,
        placed: Placed,
    ) -> Self {
        Self {
            summary,
            lines,
            neighbours: placed.neighbours,
            version: placed.version,
        }
    }

    /// Its dates, status and sums.
    #[must_use]
    pub const fn summary(&self) -> StatementSummary {
        self.summary
    }

    /// Its lines.
    #[must_use]
    pub const fn lines(&self) -> &StatementLines {
        &self.lines
    }

    /// The months around it.
    #[must_use]
    pub const fn neighbours(&self) -> Neighbouring {
        self.neighbours
    }

    /// The version an action on it names.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

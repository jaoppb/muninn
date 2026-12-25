//! A statement and the month it is named by, as another slice asks for it.

use muninn_core::calendar::Month;

use crate::domain::Statement;

/// The statement a purchase is on, with its month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedStatement {
    statement: Statement,
    month: Month,
}

impl NamedStatement {
    pub(super) const fn new(statement: Statement, month: Month) -> Self {
        Self { statement, month }
    }

    /// The statement.
    #[must_use]
    pub const fn statement(&self) -> Statement {
        self.statement
    }

    /// The month it is named by.
    #[must_use]
    pub const fn month(&self) -> Month {
        self.month
    }
}

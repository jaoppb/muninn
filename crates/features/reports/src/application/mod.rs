//! The queries of the slice and what they need from the outside.

use std::future::Future;

use muninn_core::event_store::Cause;
use muninn_core::ids::UserId;
use muninn_core::money::MoneyError;

use crate::domain::{Month, MonthFacts, MonthReport};

/// The database is busy; trying again later may work.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("the database is busy")]
pub struct Busy;

/// Why a query port failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// For now.
    #[error("the reports are unavailable")]
    Busy(#[source] Cause),
    /// For another reason.
    #[error("the reports failed")]
    Failed(#[source] Cause),
}

/// Why there is no report.
#[derive(Debug, thiserror::Error)]
pub enum ReportError {
    /// A sum does not fit.
    #[error("the month cannot be summed")]
    Money(#[from] MoneyError),
    /// The port.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Whose month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonthQuery {
    owner: UserId,
    month: Month,
}

impl MonthQuery {
    /// `month` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, month: Month) -> Self {
        Self { owner, month }
    }

    /// Whose.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// Which month.
    #[must_use]
    pub const fn month(&self) -> Month {
        self.month
    }
}

/// What is known of a person's months.
pub trait MonthViews: Send + Sync + 'static {
    /// The accounts and tags of the query's owner, and no one else's, in its month.
    fn facts(
        &self,
        query: MonthQuery,
    ) -> impl Future<Output = Result<MonthFacts, PortError>> + Send;
}

/// The report use cases.
#[derive(Debug, Clone)]
pub struct Reports<V>(V);

impl<V: MonthViews> Reports<V> {
    /// Over `views`.
    #[must_use]
    pub const fn new(views: V) -> Self {
        Self(views)
    }

    /// The month view.
    ///
    /// # Errors
    ///
    /// [`ReportError`].
    pub async fn month(&self, query: MonthQuery) -> Result<MonthReport, ReportError> {
        let facts = self.0.facts(query).await?;
        Ok(MonthReport::summed(query.month(), &facts)?)
    }
}

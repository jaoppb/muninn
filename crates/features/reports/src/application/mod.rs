//! The queries of the slice and what they need from the outside.

use std::future::Future;

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::{CalendarDate, Clock};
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
    today: Option<CalendarDate>,
}

impl MonthQuery {
    /// `month` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, month: Month) -> Self {
        Self {
            owner,
            month,
            today: None,
        }
    }

    /// The same asked on `today`, which decides which statements are closed.
    #[must_use]
    pub const fn asked_on(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    /// The day it is asked, when it was said.
    #[must_use]
    pub const fn today(&self) -> Option<CalendarDate> {
        self.today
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
#[derive(Clone)]
pub struct Reports<V> {
    views: V,
    clock: Arc<dyn Clock>,
}

impl<V> fmt::Debug for Reports<V> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Reports").finish_non_exhaustive()
    }
}

impl<V: MonthViews> Reports<V> {
    /// Over `views`, reading the day from `clock`.
    #[must_use]
    pub fn new(views: V, clock: Arc<dyn Clock>) -> Self {
        Self { views, clock }
    }

    /// The month view.
    ///
    /// # Errors
    ///
    /// [`ReportError`].
    pub async fn month(&self, query: MonthQuery) -> Result<MonthReport, ReportError> {
        let query = query.asked_on(self.clock.now().utc_date());
        let facts = self.views.facts(query).await?;
        Ok(MonthReport::summed(query.month(), &facts)?)
    }
}

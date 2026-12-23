//! A [`Spending`] of any type, so that the handlers need not name what `crates/server` wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::money::Money;

use crate::application::{PortError, Spending, SpendingQuery};
use crate::domain::Purchase;

type Answer<'port, T> = Pin<Box<dyn Future<Output = Result<T, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed_spent(&self, query: SpendingQuery) -> Answer<'_, Money>;
    fn boxed_purchases(&self, query: SpendingQuery) -> Answer<'_, Vec<Purchase>>;
}

impl<T: Spending> Boxed for T {
    fn boxed_spent(&self, query: SpendingQuery) -> Answer<'_, Money> {
        Box::pin(self.spent(query))
    }

    fn boxed_purchases(&self, query: SpendingQuery) -> Answer<'_, Vec<Purchase>> {
        Box::pin(self.purchases(query))
    }
}

/// Some implementation of [`Spending`].
#[derive(Clone)]
pub struct AnySpending(Arc<dyn Boxed>);

impl AnySpending {
    /// Holds `spending`.
    #[must_use]
    pub fn new(spending: impl Spending) -> Self {
        Self(Arc::new(spending))
    }
}

impl fmt::Debug for AnySpending {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnySpending")
    }
}

impl Spending for AnySpending {
    fn spent(&self, query: SpendingQuery) -> impl Future<Output = Result<Money, PortError>> + Send {
        self.0.boxed_spent(query)
    }

    fn purchases(
        &self,
        query: SpendingQuery,
    ) -> impl Future<Output = Result<Vec<Purchase>, PortError>> + Send {
        self.0.boxed_purchases(query)
    }
}

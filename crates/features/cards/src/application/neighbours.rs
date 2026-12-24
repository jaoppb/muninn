//! What the card use cases ask of the other slices.

use std::future::Future;

use muninn_core::money::Money;

use super::{Asking, CardBanks, LinkedBank, PortError, Spending, SpendingQuery};
use crate::domain::{BankId, Purchase};

/// The spending on the cards and the banks they are of.
#[derive(Debug, Clone)]
pub struct Neighbours<S, B> {
    spending: S,
    banks: B,
}

impl<S, B> Neighbours<S, B> {
    /// Asking `spending` and `banks`.
    #[must_use]
    pub const fn new(spending: S, banks: B) -> Self {
        Self { spending, banks }
    }
}

impl<S: Spending, B: CardBanks> Spending for Neighbours<S, B> {
    fn spent(&self, query: SpendingQuery) -> impl Future<Output = Result<Money, PortError>> + Send {
        self.spending.spent(query)
    }

    fn purchases(
        &self,
        query: SpendingQuery,
    ) -> impl Future<Output = Result<Vec<Purchase>, PortError>> + Send {
        self.spending.purchases(query)
    }
}

impl<S: Spending, B: CardBanks> CardBanks for Neighbours<S, B> {
    fn find(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<LinkedBank>, PortError>> + Send {
        self.banks.find(asking, bank_id)
    }
}

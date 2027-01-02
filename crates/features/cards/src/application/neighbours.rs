//! What the card use cases ask of the other slices.

use std::future::Future;

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_core::money::Money;

use super::{Asking, CardBanks, LinkedBank, PortError, Spending, SpendingQuery, Today};
use crate::domain::{BankId, Purchase};

/// The spending on the cards, the banks they are of and the day it is for their owners.
#[derive(Debug, Clone)]
pub struct Neighbours<S, B, D> {
    spending: S,
    banks: B,
    days: D,
}

impl<S, B, D> Neighbours<S, B, D> {
    /// Asking `spending`, `banks` and `days`.
    #[must_use]
    pub const fn new(spending: S, banks: B, days: D) -> Self {
        Self {
            spending,
            banks,
            days,
        }
    }
}

impl<S: Spending, B: CardBanks, D: Send + Sync + 'static> Spending for Neighbours<S, B, D> {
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

impl<S: Spending, B: CardBanks, D: Send + Sync + 'static> CardBanks for Neighbours<S, B, D> {
    fn find(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<LinkedBank>, PortError>> + Send {
        self.banks.find(asking, bank_id)
    }
}

impl<S: Spending, B: CardBanks, D: Today> Today for Neighbours<S, B, D> {
    fn today(&self, owner: UserId) -> impl Future<Output = Result<CalendarDate, PortError>> + Send {
        self.days.today(owner)
    }
}

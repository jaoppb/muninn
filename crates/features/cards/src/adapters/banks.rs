//! A [`CardBanks`] of any type, so that the handlers need not name what `crates/server` wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::application::{Asking, CardBanks, LinkedBank, PortError};
use crate::domain::BankId;

type Found<'port> =
    Pin<Box<dyn Future<Output = Result<Option<LinkedBank>, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed_find(&self, asking: Asking, bank_id: BankId) -> Found<'_>;
}

impl<T: CardBanks> Boxed for T {
    fn boxed_find(&self, asking: Asking, bank_id: BankId) -> Found<'_> {
        Box::pin(self.find(asking, bank_id))
    }
}

/// Some implementation of [`CardBanks`].
#[derive(Clone)]
pub struct AnyCardBanks(Arc<dyn Boxed>);

impl AnyCardBanks {
    /// Holds `banks`.
    #[must_use]
    pub fn new(banks: impl CardBanks) -> Self {
        Self(Arc::new(banks))
    }
}

impl fmt::Debug for AnyCardBanks {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyCardBanks")
    }
}

impl CardBanks for AnyCardBanks {
    fn find(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<LinkedBank>, PortError>> + Send {
        self.0.boxed_find(asking, bank_id)
    }
}

//! A [`PayingAccounts`] of any type, so that the handlers need not name what `crates/server`
//! wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::ids::UserId;

use crate::application::{PayingAccounts, PayingStanding, PortError};
use crate::domain::PayingAccountId;

type Answer<'port> =
    Pin<Box<dyn Future<Output = Result<Option<PayingStanding>, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed(&self, owner: UserId, account: PayingAccountId) -> Answer<'_>;
}

impl<T: PayingAccounts> Boxed for T {
    fn boxed(&self, owner: UserId, account: PayingAccountId) -> Answer<'_> {
        Box::pin(self.standing(owner, account))
    }
}

/// Some implementation of [`PayingAccounts`].
#[derive(Clone)]
pub struct AnyPayingAccounts(Arc<dyn Boxed>);

impl AnyPayingAccounts {
    /// Holds `accounts`.
    #[must_use]
    pub fn new(accounts: impl PayingAccounts) -> Self {
        Self(Arc::new(accounts))
    }
}

impl fmt::Debug for AnyPayingAccounts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyPayingAccounts")
    }
}

impl PayingAccounts for AnyPayingAccounts {
    fn standing(
        &self,
        owner: UserId,
        account: PayingAccountId,
    ) -> impl Future<Output = Result<Option<PayingStanding>, PortError>> + Send {
        self.0.boxed(owner, account)
    }
}

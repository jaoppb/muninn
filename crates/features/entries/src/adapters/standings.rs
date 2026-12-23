//! An [`AccountStandings`] of any type, so that the handlers need not name what `crates/server`
//! wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::ids::UserId;

use crate::application::{AccountStanding, AccountStandings, PortError};
use crate::domain::AccountId;

type Answer<'port> =
    Pin<Box<dyn Future<Output = Result<Option<AccountStanding>, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed(&self, owner: UserId, account: AccountId) -> Answer<'_>;
}

impl<T: AccountStandings> Boxed for T {
    fn boxed(&self, owner: UserId, account: AccountId) -> Answer<'_> {
        Box::pin(self.standing(owner, account))
    }
}

/// Some implementation of [`AccountStandings`].
#[derive(Clone)]
pub struct AnyStandings(Arc<dyn Boxed>);

impl AnyStandings {
    /// Holds `standings`.
    #[must_use]
    pub fn new(standings: impl AccountStandings) -> Self {
        Self(Arc::new(standings))
    }
}

impl fmt::Debug for AnyStandings {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyStandings")
    }
}

impl AccountStandings for AnyStandings {
    fn standing(
        &self,
        owner: UserId,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<AccountStanding>, PortError>> + Send {
        self.0.boxed(owner, account)
    }
}

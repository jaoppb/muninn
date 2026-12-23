//! A [`TagStandings`] of any type, so that the handlers need not name what `crates/server`
//! wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::ids::UserId;

use crate::application::{PortError, TagStanding, TagStandings};
use crate::domain::TagId;

type Answer<'port> =
    Pin<Box<dyn Future<Output = Result<Option<TagStanding>, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed(&self, owner: UserId, tag: TagId) -> Answer<'_>;
}

impl<T: TagStandings> Boxed for T {
    fn boxed(&self, owner: UserId, tag: TagId) -> Answer<'_> {
        Box::pin(self.standing(owner, tag))
    }
}

/// Some implementation of [`TagStandings`].
#[derive(Clone)]
pub struct AnyTagStandings(Arc<dyn Boxed>);

impl AnyTagStandings {
    /// Holds `standings`.
    #[must_use]
    pub fn new(standings: impl TagStandings) -> Self {
        Self(Arc::new(standings))
    }
}

impl fmt::Debug for AnyTagStandings {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyTagStandings")
    }
}

impl TagStandings for AnyTagStandings {
    fn standing(
        &self,
        owner: UserId,
        tag: TagId,
    ) -> impl Future<Output = Result<Option<TagStanding>, PortError>> + Send {
        self.0.boxed(owner, tag)
    }
}

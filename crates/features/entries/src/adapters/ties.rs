//! A [`Ties`] of any type, so that the handlers need not name what `crates/server` wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::event_store::Part;

use crate::application::{EntryRequest, PortError, Ties};

type Answer<'port> = Pin<Box<dyn Future<Output = Result<Option<Part>, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed_voiding(&self, request: EntryRequest) -> Answer<'_>;
}

impl<T: Ties> Boxed for T {
    fn boxed_voiding(&self, request: EntryRequest) -> Answer<'_> {
        Box::pin(self.voiding(request))
    }
}

/// Some implementation of [`Ties`].
#[derive(Clone)]
pub struct AnyTies(Arc<dyn Boxed>);

impl AnyTies {
    /// Holds `ties`.
    #[must_use]
    pub fn new(ties: impl Ties) -> Self {
        Self(Arc::new(ties))
    }
}

impl fmt::Debug for AnyTies {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyTies")
    }
}

impl Ties for AnyTies {
    fn voiding(
        &self,
        request: EntryRequest,
    ) -> impl Future<Output = Result<Option<Part>, PortError>> + Send {
        self.0.boxed_voiding(request)
    }
}

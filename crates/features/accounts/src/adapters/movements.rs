//! A [`Movements`] of any type, so that the handlers need not name what `crates/server` wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::money::Money;

use crate::application::{MovementWindow, Movements, PortError};

type Answer<'port> = Pin<Box<dyn Future<Output = Result<Money, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed(&self, window: MovementWindow) -> Answer<'_>;
}

impl<T: Movements> Boxed for T {
    fn boxed(&self, window: MovementWindow) -> Answer<'_> {
        Box::pin(self.net(window))
    }
}

/// Some implementation of [`Movements`].
#[derive(Clone)]
pub struct AnyMovements(Arc<dyn Boxed>);

impl AnyMovements {
    /// Holds `movements`.
    #[must_use]
    pub fn new(movements: impl Movements) -> Self {
        Self(Arc::new(movements))
    }
}

impl fmt::Debug for AnyMovements {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyMovements")
    }
}

impl Movements for AnyMovements {
    fn net(&self, window: MovementWindow) -> impl Future<Output = Result<Money, PortError>> + Send {
        self.0.boxed(window)
    }
}

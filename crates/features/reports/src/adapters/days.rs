//! A [`Today`] of any type, so that the handlers need not name what `crates/server` wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;

use crate::application::{PortError, Today};

type Answer<'port> = Pin<Box<dyn Future<Output = Result<CalendarDate, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed_today(&self, owner: UserId) -> Answer<'_>;
}

impl<T: Today> Boxed for T {
    fn boxed_today(&self, owner: UserId) -> Answer<'_> {
        Box::pin(self.today(owner))
    }
}

/// Some implementation of [`Today`].
#[derive(Clone)]
pub struct AnyDays(Arc<dyn Boxed>);

impl AnyDays {
    /// Holds `days`.
    #[must_use]
    pub fn new(days: impl Today) -> Self {
        Self(Arc::new(days))
    }
}

impl fmt::Debug for AnyDays {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyDays")
    }
}

impl Today for AnyDays {
    fn today(&self, owner: UserId) -> impl Future<Output = Result<CalendarDate, PortError>> + Send {
        self.0.boxed_today(owner)
    }
}

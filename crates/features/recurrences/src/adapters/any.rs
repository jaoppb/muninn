//! A [`Catalog`] and a [`Today`] of any type, so that the handlers need not name what
//! `crates/server` wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;

use crate::application::{Catalog, PortError, Standing, Today};
use crate::domain::Reference;

type Found<'port> =
    Pin<Box<dyn Future<Output = Result<Option<Standing>, PortError>> + Send + 'port>>;

type Dated<'port> = Pin<Box<dyn Future<Output = Result<CalendarDate, PortError>> + Send + 'port>>;

trait BoxedCatalog: Send + Sync {
    fn boxed(&self, owner: UserId, reference: Reference) -> Found<'_>;
}

impl<T: Catalog> BoxedCatalog for T {
    fn boxed(&self, owner: UserId, reference: Reference) -> Found<'_> {
        Box::pin(self.standing(owner, reference))
    }
}

trait BoxedToday: Send + Sync {
    fn boxed(&self, owner: UserId) -> Dated<'_>;
}

impl<T: Today> BoxedToday for T {
    fn boxed(&self, owner: UserId) -> Dated<'_> {
        Box::pin(self.today(owner))
    }
}

/// Some implementation of [`Catalog`].
#[derive(Clone)]
pub struct AnyCatalog(Arc<dyn BoxedCatalog>);

impl AnyCatalog {
    /// Holds `catalog`.
    #[must_use]
    pub fn new(catalog: impl Catalog + 'static) -> Self {
        Self(Arc::new(catalog))
    }
}

impl fmt::Debug for AnyCatalog {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyCatalog")
    }
}

impl Catalog for AnyCatalog {
    fn standing(
        &self,
        owner: UserId,
        reference: Reference,
    ) -> impl Future<Output = Result<Option<Standing>, PortError>> + Send {
        self.0.boxed(owner, reference)
    }
}

/// Some implementation of [`Today`].
#[derive(Clone)]
pub struct AnyToday(Arc<dyn BoxedToday>);

impl AnyToday {
    /// Holds `days`.
    #[must_use]
    pub fn new(days: impl Today + 'static) -> Self {
        Self(Arc::new(days))
    }
}

impl fmt::Debug for AnyToday {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyToday")
    }
}

impl Today for AnyToday {
    fn today(&self, owner: UserId) -> impl Future<Output = Result<CalendarDate, PortError>> + Send {
        self.0.boxed(owner)
    }
}

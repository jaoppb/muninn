//! The HTTP adapter: `/recurrences` (ADR 0017).

mod changes;
mod extract;
mod handlers;
mod refusal;
mod unknown;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::sqlite::SqliteRecurrences;
use crate::adapters::{AnyCatalog, AnyToday};
use crate::application::{RecurrenceBook, RecurrenceBookPorts};

/// What the server builds the book of recurrences from.
#[derive(Debug, Clone, Copy)]
pub struct ServedPorts;

impl RecurrenceBookPorts for ServedPorts {
    type Store = SqliteRecurrences;
    type Catalog = AnyCatalog;
    type Today = AnyToday;
}

/// The recurrence use cases as the server runs them.
pub type RecurrenceService = RecurrenceBook<ServedPorts>;

/// The routes, relative to the API root.
#[must_use]
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<RecurrenceService>: FromRef<S>,
{
    records().merge(changes())
}

fn records<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<RecurrenceService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(handlers::declare, handlers::list))
        .routes(routes!(handlers::show, handlers::edit))
        .routes(routes!(handlers::dates))
}

fn changes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<RecurrenceService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(changes::pause, changes::resume))
        .routes(routes!(changes::end))
}

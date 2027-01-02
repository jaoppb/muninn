//! The HTTP adapter: `/recurrences` (ADR 0017).

mod changes;
mod extract;
mod handlers;
mod occurrences;
mod refusal;
mod settle;
mod unknown;
mod wire;

pub use refusal::EntryRefused;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::sqlite::SqliteRecurrences;
use crate::adapters::{AnyCatalog, AnyEntries, AnyToday};
use crate::application::{RecurrenceBook, RecurrenceBookPorts};

/// What the server builds the book of recurrences from.
#[derive(Debug, Clone, Copy)]
pub struct ServedPorts;

impl RecurrenceBookPorts for ServedPorts {
    type Store = SqliteRecurrences;
    type Catalog = AnyCatalog;
    type Today = AnyToday;
    type Entries = AnyEntries;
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
    records().merge(changes()).merge(occurrences())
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

fn occurrences<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<RecurrenceService>: FromRef<S>,
{
    let reads = OpenApiRouter::new()
        .routes(routes!(occurrences::list))
        .routes(routes!(occurrences::show))
        .routes(routes!(occurrences::upcoming));
    reads.merge(settled())
}

fn settled<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<RecurrenceService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(settle::confirm))
        .routes(routes!(settle::adjust, settle::unadjust))
        .routes(routes!(settle::skip, settle::undo_skip))
        .routes(routes!(settle::skip_overdue))
}

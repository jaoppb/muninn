//! `/transfers` and `/accounts/{id}/transfers` (ADR 0011).

mod actions;
mod answers;
mod asked;
mod extract;
mod handlers;
mod list;
mod refusal;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::AnyTagStandings;
use crate::adapters::sqlite::{SqliteAccounts, SqliteTransfers};
use crate::application::TransferBook;

/// The transfer use cases as the server runs them.
pub type TransferService = TransferBook<SqliteTransfers, SqliteAccounts, AnyTagStandings>;

/// The routes, relative to the API root.
pub(super) fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<TransferService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(list::list, handlers::register))
        .routes(routes!(handlers::get))
        .routes(routes!(actions::amend))
        .routes(routes!(actions::void))
        .routes(routes!(list::list_of_account))
}

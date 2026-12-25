//! `/cards/{id}/statements` (ADR 0017).

mod actions;
mod extract;
mod handlers;
mod payment_lines;
mod purchase_lines;
mod refund_lines;
mod refusal;
mod resources;
mod standing;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::CardNeighbours;
use crate::adapters::AnyPayingAccounts;
use crate::adapters::sqlite::SqliteCards;
use crate::application::StatementBook;

/// The statement use cases as the server runs them.
pub type StatementService = StatementBook<SqliteCards, CardNeighbours, AnyPayingAccounts>;

/// The routes, relative to the API root.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<StatementService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(handlers::list))
        .routes(routes!(handlers::get))
        .routes(routes!(actions::pay))
        .routes(routes!(handlers::get_payment))
        .routes(routes!(actions::void_payment))
        .routes(routes!(actions::change_due_date))
}

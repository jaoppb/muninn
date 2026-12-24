//! The HTTP adapter: `/cards` (ADR 0011).

mod actions;
mod cards;
mod extract;
mod refunding;
mod refusal;
mod resources;
mod shown;
mod statements;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::sqlite::SqliteCards;
use crate::adapters::{AnyCardBanks, AnySpending};
use crate::application::{CardBook, Neighbours};

pub use statements::{StatementService, routes as statement_routes};

/// The card use cases as the server runs them.
pub type CardService = CardBook<SqliteCards, CardNeighbours>;

/// What the cards ask of the other slices, as the server wires it.
pub type CardNeighbours = Neighbours<AnySpending, AnyCardBanks>;

/// The routes, relative to the API root.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<CardService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(cards::list, cards::register))
        .routes(routes!(cards::get))
        .routes(routes!(actions::edit))
        .routes(routes!(actions::change_icon))
        .routes(routes!(actions::change_color))
        .routes(routes!(refunding::change_installment_refund))
        .routes(routes!(actions::archive))
}

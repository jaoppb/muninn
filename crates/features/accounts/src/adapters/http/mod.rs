//! The HTTP adapter: `/accounts` and `/transfers` (ADR 0011).

mod accounts;
mod actions;
mod extract;
mod listing;
mod open_body;
mod refusal;
mod transfer;
mod unknown;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::sqlite::SqliteAccounts;
use crate::adapters::{AnyBankDirectory, AnyMovements};
use crate::application::AccountBook;
pub use transfer::TransferService;

/// The account use cases as the server runs them.
pub type AccountService = AccountBook<SqliteAccounts, AnyMovements, AnyBankDirectory>;

/// The routes, relative to the API root.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<AccountService>: FromRef<S>,
    Arc<TransferService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(accounts::list, accounts::open))
        .routes(routes!(accounts::get))
        .routes(routes!(actions::rename))
        .routes(routes!(actions::correct_opening))
        .merge(looks())
        .routes(routes!(actions::archive))
        .merge(transfer::routes())
}

/// The changes of icon and color.
fn looks<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<AccountService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(actions::change_icon))
        .routes(routes!(actions::change_color))
}

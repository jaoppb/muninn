//! The HTTP adapter: `/banks` (ADR 0011).

mod actions;
mod banks;
mod extract;
mod refusal;
mod resources;
mod states;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::sqlite::SqliteBanks;
use crate::application::BankBook;

/// The bank use cases as the server runs them.
pub type BankService = BankBook<SqliteBanks>;

/// The routes, relative to the API root.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<BankService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(banks::list, banks::create))
        .routes(routes!(banks::get))
        .routes(routes!(actions::rename))
        .merge(looks())
        .routes(routes!(states::archive))
        .routes(routes!(states::unarchive))
}

/// The changes of icon and color.
fn looks<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<BankService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(actions::change_icon))
        .routes(routes!(actions::change_color))
}

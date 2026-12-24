//! `/refunds`: register, get, amend and void.

mod handlers;
mod refusal;
mod target;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::RefundService;

pub(super) fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<RefundService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(handlers::register))
        .routes(routes!(handlers::get))
        .routes(routes!(handlers::amend))
        .routes(routes!(handlers::void))
}

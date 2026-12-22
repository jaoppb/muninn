//! The HTTP adapter: `/tags` (ADR 0011).

mod actions;
mod extract;
mod refusal;
mod tags;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::sqlite::SqliteTags;
use crate::application::TagBook;

/// The tag use cases as the server runs them.
pub type TagService = TagBook<SqliteTags>;

/// The routes, relative to the API root.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<TagService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(tags::list, tags::create))
        .routes(routes!(tags::get))
        .routes(routes!(actions::rename))
        .routes(routes!(actions::archive))
        .routes(routes!(actions::unarchive))
}

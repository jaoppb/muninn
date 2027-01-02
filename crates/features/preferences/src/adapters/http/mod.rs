//! The routes of the time zone choice and of the list of zones (ADR 0017).

mod choice;
mod extract;
mod refusal;
mod wire;
mod zones;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::sqlite::SqlitePreferences;
use crate::application::PreferenceBook;

/// The preference use cases as the server runs them.
pub type PreferenceService = PreferenceBook<SqlitePreferences>;

/// The routes, for a state that holds the service.
#[must_use]
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<PreferenceService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(choice::read, choice::choose, choice::clear))
        .routes(routes!(zones::list))
}

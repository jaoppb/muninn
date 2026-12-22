//! Liveness and readiness. Neither tells an anonymous caller which release is running.

use std::error::Error;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use muninn_shared::store::Store;
use serde::Serialize;

use crate::error::ErrorCode;

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

/// The process is serving.
async fn live() -> Json<Health> {
    Json(Health { status: "ok" })
}

/// The server can do its work: the database answers.
async fn ready(State(store): State<Store>) -> Result<Json<Health>, ErrorCode> {
    store.ping().await.map_err(|error| unavailable(&error))?;
    Ok(Json(Health { status: "ok" }))
}

/// The cause is logged and never returned.
fn unavailable(error: &dyn Error) -> ErrorCode {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "the database does not answer");
    ErrorCode::Unavailable
}

/// The health routes, relative to the API root.
pub fn routes(store: Store) -> Router {
    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .with_state(store)
}

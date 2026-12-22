//! Liveness and readiness. Neither tells an anonymous caller which release is running.

use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

/// The process is serving.
async fn live() -> Json<Health> {
    Json(Health { status: "ok" })
}

/// The server can do its work. Nothing to wait for until it opens a database.
async fn ready() -> Json<Health> {
    Json(Health { status: "ok" })
}

/// The health routes, relative to the API root.
pub fn routes() -> Router {
    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
}

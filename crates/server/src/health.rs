//! Liveness and readiness. Neither tells an anonymous caller which release is running.

use std::error::Error;

use axum::Json;
use axum::extract::{FromRef, State};
use muninn_shared::http::{ErrorBody, ErrorCode};
use muninn_shared::store::Store;
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

/// The answer of a passing health check.
#[derive(Serialize, ToSchema)]
struct Health {
    status: &'static str,
}

/// The process is serving.
#[utoipa::path(get, path = "/health/live", responses((status = 200, description = "The process is serving", body = Health)))]
async fn live() -> Json<Health> {
    Json(Health { status: "ok" })
}

/// The server can do its work: the database answers.
#[utoipa::path(
    get,
    path = "/health/ready",
    responses(
        (status = 200, description = "The server can do its work", body = Health),
        (status = 503, description = "The database does not answer: `unavailable`", body = ErrorBody),
    )
)]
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
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Store: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(live))
        .routes(routes!(ready))
}

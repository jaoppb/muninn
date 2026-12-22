//! `GET /registration`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use muninn_shared::http::{ErrorBody, Failure};

use super::Service;
use super::refusal::refusal;
use super::wire::RegistrationResource;

/// Who can register right now.
#[utoipa::path(
    get,
    path = "/registration",
    responses(
        (status = 200, description = "What a visitor may do about signing up", body = RegistrationResource),
        (status = 500, description = "`internal_error`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn status(
    State(service): State<Arc<Service>>,
) -> Result<Json<RegistrationResource>, Failure> {
    let status = service.registration_status().await;
    let status = status.map_err(|error| refusal(&error.into()))?;
    Ok(Json(status.into()))
}

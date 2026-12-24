//! `POST /cards/{id}/change-installment-refund`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRef, State};
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, ErrorCode, Failure};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::CardService;
use super::extract::Target;
use super::refusal::refused;
use super::resources::{CardResource, answer};
use super::shown::shown;
use super::wire::ChangeCardInstallmentRefundBody;
use crate::application::Edit;

pub(super) fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<CardService>: FromRef<S>,
{
    OpenApiRouter::new().routes(routes!(change_installment_refund))
}

/// Set what refunds of the card's installment purchases do by default. Refunds already
/// registered keep the rule they were registered with.
#[utoipa::path(
    post,
    path = "/cards/{id}/change-installment-refund",
    operation_id = "change_card_installment_refund",
    params(
        ("id" = String, Path, description = "The card"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = ChangeCardInstallmentRefundBody,
    responses(
        (status = 200, description = "The card as it is now", body = CardResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`card_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn change_installment_refund(
    State(service): State<Arc<CardService>>,
    target: Target,
    body: Result<Json<ChangeCardInstallmentRefundBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    let Json(body) = body?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let rule = body.installment_refund.into();
    let found = service.change_installment_refund(edit, rule).await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&shown(&service, target.request(), found).await?))
}

//! `/expenses`: register, get, amend and void.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{FromRef, Path, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, Actor, ErrorBody, ErrorCode, Failure, etag};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::super::ExpenseService;
use super::super::extract::Caller;
use super::super::serve::read;
use super::super::wire::{VersionBody, item_id};
use super::extract::{Target, key, request};
use super::refusal::{Counterparty, refusal, refused};
use super::wire::{AmendExpenseBody, ExpenseResource, RegisterExpenseBody, Sent};
use crate::domain::{EntryProfile, ExpenseKind};

const PLACE: Counterparty = Counterparty {
    field: "placeId",
    unknown: ErrorCode::UnknownPlace,
    archived: ErrorCode::PlaceArchived,
};

/// An expense as the answer to a request for it, with its `ETag`.
fn answer(found: &EntryProfile<ExpenseKind>) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(found.version()))]);
    (headers, Json(ExpenseResource::from(found)))
}

/// Register an expense. It lowers the balance of the account.
#[utoipa::path(
    post,
    path = "/expenses",
    operation_id = "register_expense",
    request_body = RegisterExpenseBody,
    responses(
        (status = 201, description = "The new expense", body = ExpenseResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `too_many_tags`, `unknown_account`, `account_archived`, `unknown_place`, `place_archived`, `unknown_tag` or `tag_archived`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn register(
    State(service): State<Arc<ExpenseService>>,
    caller: Caller,
    body: Result<Json<RegisterExpenseBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let unreadable = || ErrorCode::InvalidRequest.naming("id");
    let entry_id = item_id(&body.entry_id).ok_or_else(unreadable)?;
    let details = Sent::from(body).details()?;
    let found = service.register(request(&caller, entry_id), details).await;
    let found = found.map_err(|error| refusal(&error, PLACE))?;
    let location = format!("{API_BASE}/expenses/{entry_id}");
    let headers = AppendHeaders([(header::LOCATION, location)]);
    Ok((StatusCode::CREATED, headers, answer(&found)))
}

/// One expense, voided or not.
#[utoipa::path(
    get,
    path = "/expenses/{id}",
    operation_id = "get_expense",
    params(("id" = String, Path, description = "The expense")),
    responses(
        (status = 200, description = "The expense", body = ExpenseResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn get(
    State(service): State<Arc<ExpenseService>>,
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let found = service.get(key(actor, path)?).await;
    let found = found.map_err(|error| refusal(&error, PLACE))?;
    Ok(answer(&found))
}

/// Replace the values of an expense. The same values again record nothing. Archived records the
/// expense already uses may stay.
#[utoipa::path(
    post,
    path = "/expenses/{id}/amend",
    operation_id = "amend_expense",
    params(
        ("id" = String, Path, description = "The expense"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = AmendExpenseBody,
    responses(
        (status = 200, description = "The expense as it is now", body = ExpenseResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `entry_voided`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `too_many_tags`, `unknown_account`, `account_archived`, `unknown_place`, `place_archived`, `unknown_tag` or `tag_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn amend(
    State(service): State<Arc<ExpenseService>>,
    target: Target,
    body: Result<Json<AmendExpenseBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let details = Sent::from(body).details()?;
    let found = service.amend(seen.edit, details).await;
    let found = found.map_err(|error| refused(&error, seen.precondition, PLACE))?;
    Ok(answer(&found))
}

/// Void an expense: the balance is restored and the expense takes no change. There is no way back.
#[utoipa::path(
    post,
    path = "/expenses/{id}/void",
    operation_id = "void_expense",
    params(
        ("id" = String, Path, description = "The expense"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = VersionBody,
    responses(
        (status = 200, description = "The voided expense", body = ExpenseResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `entry_voided`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn void(
    State(service): State<Arc<ExpenseService>>,
    target: Target,
    body: Result<Json<VersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen(read(body)?.version)?;
    let found = service.void(seen.edit).await;
    let found = found.map_err(|error| refused(&error, seen.precondition, PLACE))?;
    Ok(answer(&found))
}

pub(in crate::adapters::http) fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<ExpenseService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(register))
        .routes(routes!(get))
        .routes(routes!(amend))
        .routes(routes!(void))
}

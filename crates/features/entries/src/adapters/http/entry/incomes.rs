//! `/incomes`: register, get, amend and void.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{FromRef, Path, State};
use axum::response::IntoResponse;
use muninn_core::calendar::CalendarDate;
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::super::IncomeService;
use super::super::extract::Caller;
use super::super::serve::read;
use super::super::wire::VersionBody;
use super::extract::{Creation, Target, key};
use super::refusal::Counterparty;
use super::serve::{HttpEntry, amended, chosen, registered, shown, voided};
use super::wire::{AmendIncomeBody, IncomeResource, RegisterIncomeBody};
use crate::domain::{EntryProfile, IncomeKind};

impl HttpEntry for IncomeKind {
    const COLLECTION: &'static str = "incomes";
    const COUNTERPARTY: Counterparty = Counterparty::new("sourceId", ErrorCode::UnknownSource)
        .archived_as(ErrorCode::SourceArchived);
    type Resource = IncomeResource;

    fn resource(found: &EntryProfile<Self>, _: Option<CalendarDate>) -> IncomeResource {
        found.into()
    }
}

/// Register an income. It raises the balance of the account.
#[utoipa::path(
    post,
    path = "/incomes",
    operation_id = "register_income",
    request_body = RegisterIncomeBody,
    responses(
        (status = 201, description = "The new income", body = IncomeResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `too_many_tags`, `method_not_accepted`, `unknown_account`, `account_archived`, `unknown_source`, `source_archived`, `unknown_tag` or `tag_archived`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn register(
    State(service): State<Arc<IncomeService>>,
    caller: Caller,
    body: Result<Json<RegisterIncomeBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let entry_id = chosen(&body.entry_id)?;
    let creation = Creation::new(&caller, entry_id);
    registered(&service, creation, body.details()?).await
}

/// One income, voided or not.
#[utoipa::path(
    get,
    path = "/incomes/{id}",
    operation_id = "get_income",
    params(("id" = String, Path, description = "The income")),
    responses(
        (status = 200, description = "The income", body = IncomeResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn get(
    State(service): State<Arc<IncomeService>>,
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    shown(&service, key(actor, path)?).await
}

/// Replace the values of an income. The same values again record nothing. Archived records the
/// income already uses may stay.
#[utoipa::path(
    post,
    path = "/incomes/{id}/amend",
    operation_id = "amend_income",
    params(
        ("id" = String, Path, description = "The income"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = AmendIncomeBody,
    responses(
        (status = 200, description = "The income as it is now", body = IncomeResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `entry_voided`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `too_many_tags`, `method_not_accepted`, `unknown_account`, `account_archived`, `unknown_source`, `source_archived`, `unknown_tag` or `tag_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn amend(
    State(service): State<Arc<IncomeService>>,
    target: Target,
    body: Result<Json<AmendIncomeBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    amended(&service, seen, body.details()?).await
}

/// Void an income: the balance is restored and the income takes no change. There is no way back.
#[utoipa::path(
    post,
    path = "/incomes/{id}/void",
    operation_id = "void_income",
    params(
        ("id" = String, Path, description = "The income"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = VersionBody,
    responses(
        (status = 200, description = "The voided income", body = IncomeResource),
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
    State(service): State<Arc<IncomeService>>,
    target: Target,
    body: Result<Json<VersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen(read(body)?.version)?;
    voided(&service, seen).await
}

pub(in crate::adapters::http) fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<IncomeService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(register))
        .routes(routes!(get))
        .routes(routes!(amend))
        .routes(routes!(void))
}

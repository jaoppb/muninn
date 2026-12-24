//! `/expenses`: register, get, amend and void.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{FromRef, Path, State};
use axum::response::IntoResponse;
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::super::ExpenseService;
use super::super::extract::Caller;
use super::super::serve::read;
use super::super::wire::VersionBody;
use super::extract::{Creation, Target, key};
use super::refusal::Counterparty;
use super::serve::{HttpEntry, amended, chosen, registered, shown, voided};
use super::wire::{AmendExpenseBody, ExpenseResource, RegisterExpenseBody};
use crate::application::CardStatement;
use crate::domain::{EntryProfile, ExpenseKind};

impl HttpEntry for ExpenseKind {
    const COLLECTION: &'static str = "expenses";
    const COUNTERPARTY: Counterparty =
        Counterparty::new("placeId", ErrorCode::UnknownPlace).archived_as(ErrorCode::PlaceArchived);
    type Resource = ExpenseResource;

    fn resource(found: &EntryProfile<Self>, statement: Option<CardStatement>) -> ExpenseResource {
        ExpenseResource::new(found, statement)
    }
}

/// Register an expense. One paid from an account lowers its balance; one charged on a card
/// uses its limit at once and lands on the statement open on its date, its installments on that
/// one and the next ones.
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
        (status = 422, description = "`invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `too_many_tags`, `unknown_account`, `account_archived`, `unknown_place`, `place_archived`, `unknown_tag`, `tag_archived`, `unknown_card`, `card_archived` or `method_not_accepted`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn register(
    State(service): State<Arc<ExpenseService>>,
    caller: Caller,
    body: Result<Json<RegisterExpenseBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let entry_id = chosen(&body.entry_id)?;
    let creation = Creation::new(&caller, entry_id);
    registered(&service, creation, body.details()?).await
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
    shown(&service, key(actor, path)?).await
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
        (status = 422, description = "`invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `too_many_tags`, `unknown_account`, `account_archived`, `unknown_place`, `place_archived`, `unknown_tag`, `tag_archived`, `unknown_card`, `card_archived`, `method_not_accepted`, `statement_closed` or `expense_refunded`", body = ErrorBody),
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
    amended(&service, seen, body.details()?).await
}

/// Void an expense: the balance or limit is restored and the expense takes no change. There is
/// no way back. A card purchase keeps the installments on closed statements and loses the others;
/// one wholly on closed statements cannot be voided.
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
        (status = 422, description = "`statement_closed` or `expense_refunded`", body = ErrorBody),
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
    voided(&service, seen).await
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

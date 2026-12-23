//! `GET /accounts`, `POST /accounts` and `GET /accounts/{id}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, Actor, ErrorBody, ErrorCode, Failure};

use super::AccountService;
use super::extract::{Caller, key};
use super::listing::{ListAccounts, account_id};
use super::open_body::OpenAccountBody;
use super::refusal::refusal;
use super::wire::{AccountList, AccountResource, answer};

/// The person's bank accounts, archived ones included, newest first.
#[utoipa::path(
    get,
    path = "/accounts",
    operation_id = "list_accounts",
    params(ListAccounts),
    responses(
        (status = 200, description = "One page", body = AccountList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn list(
    State(service): State<Arc<AccountService>>,
    actor: Actor,
    asked: Result<Query<ListAccounts>, QueryRejection>,
) -> Result<Json<AccountList>, Failure> {
    let Query(asked) = asked.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let page = service.list(actor.user(), asked.query()?).await;
    let page = page.map_err(|error| refusal(&error))?;
    Ok(Json(AccountList::from(&page)))
}

/// Open a bank account.
#[utoipa::path(
    post,
    path = "/accounts",
    operation_id = "open_account",
    request_body = OpenAccountBody,
    responses(
        (status = 201, description = "The new account", body = AccountResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_name` or `unknown_currency`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn open(
    State(service): State<Arc<AccountService>>,
    caller: Caller,
    body: Result<Json<OpenAccountBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let account_id =
        account_id(&body.account_id).ok_or_else(|| ErrorCode::InvalidRequest.naming("id"))?;
    let request = caller.about(account_id);
    let found = service.open(request, body.details()?).await;
    let found = found.map_err(|error| refusal(&error))?;
    let location = format!("{API_BASE}/accounts/{account_id}");
    let headers = AppendHeaders([(header::LOCATION, location)]);
    Ok((StatusCode::CREATED, headers, answer(&found)))
}

/// One bank account and its balance.
#[utoipa::path(
    get,
    path = "/accounts/{id}",
    operation_id = "get_account",
    params(("id" = String, Path, description = "The account")),
    responses(
        (status = 200, description = "The account", body = AccountResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn get(
    State(service): State<Arc<AccountService>>,
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let found = service.get(key(actor, path)?).await;
    let found = found.map_err(|error| refusal(&error))?;
    Ok(answer(&found))
}

//! `GET /banks`, `POST /banks` and `GET /banks/{id}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, ErrorBody, ErrorCode, Failure};

use super::BankService;
use super::extract::{Caller, about};
use super::refusal::refusal;
use super::resources::{BankList, BankResource, answer};
use super::wire::{CreateBankBody, ListBanks, read};
use crate::application::Request;

/// The person's banks, A to Z, the known ones included.
#[utoipa::path(
    get,
    path = "/banks",
    operation_id = "list_banks",
    params(ListBanks),
    responses(
        (status = 200, description = "One page", body = BankList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn list(
    State(service): State<Arc<BankService>>,
    caller: Caller,
    asked: Result<Query<ListBanks>, QueryRejection>,
) -> Result<Json<BankList>, Failure> {
    let Query(asked) = asked.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let page = service.list(caller.asking(), asked.query()?).await;
    let page = page.map_err(|error| refusal(&error))?;
    Ok(Json(BankList::from(&page)))
}

/// Create a bank of the person's own.
#[utoipa::path(
    post,
    path = "/banks",
    operation_id = "create_bank",
    request_body = CreateBankBody,
    responses(
        (status = 201, description = "The new bank", body = BankResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`name_taken` or `already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_name` or `unknown_icon`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn create(
    State(service): State<Arc<BankService>>,
    caller: Caller,
    body: Result<Json<CreateBankBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let new = read(body)?.bank()?;
    let request = Request::new(caller.asking(), new.bank_id());
    let bank = service.create(request, new.into_label()).await;
    let bank = bank.map_err(|error| refusal(&error))?;
    let location = format!("{API_BASE}/banks/{}", bank.key().bank_id());
    let headers = AppendHeaders([(header::LOCATION, location)]);
    Ok((StatusCode::CREATED, headers, answer(&bank)))
}

/// One bank.
#[utoipa::path(
    get,
    path = "/banks/{id}",
    operation_id = "get_bank",
    params(("id" = String, Path, description = "The bank")),
    responses(
        (status = 200, description = "The bank", body = BankResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn get(
    State(service): State<Arc<BankService>>,
    caller: Caller,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let bank = service.get(about(&caller, path)?).await;
    Ok(answer(&bank.map_err(|error| refusal(&error))?))
}

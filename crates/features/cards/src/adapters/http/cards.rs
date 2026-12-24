//! `GET /cards`, `POST /cards` and `GET /cards/{id}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, ErrorBody, ErrorCode, Failure};

use super::CardService;
use super::extract::{Caller, key};
use super::refusal::refusal;
use super::resources::{CardList, CardResource, answer};
use super::shown::{each, shown};
use super::wire::{ListCards, RegisterCardBody, card_id};

/// The person's credit cards, archived ones included, newest first.
#[utoipa::path(
    get,
    path = "/cards",
    operation_id = "list_cards",
    params(ListCards),
    responses(
        (status = 200, description = "One page", body = CardList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn list(
    State(service): State<Arc<CardService>>,
    caller: Caller,
    asked: Result<Query<ListCards>, QueryRejection>,
) -> Result<Json<CardList>, Failure> {
    let Query(asked) = asked.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let page = service.list(caller.user(), asked.query()?).await;
    let page = page.map_err(|error| refusal(&error))?;
    let items = each(&service, &caller, page.items()).await?;
    Ok(Json(CardList::new(&items, page.next())))
}

/// Register a credit card.
#[utoipa::path(
    post,
    path = "/cards",
    operation_id = "register_card",
    request_body = RegisterCardBody,
    responses(
        (status = 201, description = "The new card", body = CardResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_name`, `invalid_amount`, `invalid_day`, `unknown_currency`, `unknown_icon`, `unknown_bank`, `archived_bank`, `unknown_card_product` or `invalid_last_four`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn register(
    State(service): State<Arc<CardService>>,
    caller: Caller,
    body: Result<Json<RegisterCardBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let card_id =
        card_id(&body.head.card_id).ok_or_else(|| ErrorCode::InvalidRequest.naming("id"))?;
    let request = caller.about(card_id);
    let found = service.register(request, body.registration()?).await;
    let found = found.map_err(|error| refusal(&error))?;
    let location = format!("{API_BASE}/cards/{card_id}");
    let headers = AppendHeaders([(header::LOCATION, location)]);
    let found = shown(&service, request, found).await?;
    Ok((StatusCode::CREATED, headers, answer(&found)))
}

/// One credit card.
#[utoipa::path(
    get,
    path = "/cards/{id}",
    operation_id = "get_card",
    params(("id" = String, Path, description = "The card")),
    responses(
        (status = 200, description = "The card", body = CardResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn get(
    State(service): State<Arc<CardService>>,
    caller: Caller,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let found = service.get(key(caller.actor(), path)?).await;
    let found = found.map_err(|error| refusal(&error))?;
    let request = caller.about(found.key().card_id());
    Ok(answer(&shown(&service, request, found).await?))
}

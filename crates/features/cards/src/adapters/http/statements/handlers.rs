//! `GET /cards/{id}/statements` and `GET /cards/{id}/statements/{closingDate}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};

use super::StatementService;
use super::extract::{Listed, StatementPath};
use super::refusal::refusal;
use super::resources::{StatementList, StatementResource, answer};
use super::wire::ListStatements;
use crate::domain::CardKey;

/// The statements of a card with a purchase, a carried line or a payment, and the open one, the
/// latest first.
#[utoipa::path(
    get,
    path = "/cards/{id}/statements",
    operation_id = "list_statements",
    params(("id" = String, Path, description = "The card"), ListStatements),
    responses(
        (status = 200, description = "One page", body = StatementList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn list(
    State(service): State<Arc<StatementService>>,
    listed: Listed,
    asked: Result<Query<ListStatements>, QueryRejection>,
) -> Result<Json<StatementList>, Failure> {
    let Query(asked) = asked.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let page = service.list(listed.key(), asked.query()?).await;
    let page = page.map_err(|error| refusal(&error))?;
    Ok(Json(StatementList::from(&page)))
}

/// One statement, with its purchases and payments.
#[utoipa::path(
    get,
    path = "/cards/{id}/statements/{closing}",
    operation_id = "get_statement",
    params(
        ("id" = String, Path, description = "The card"),
        ("closing" = String, Path, description = "The closing date, `YYYY-MM-DD`"),
    ),
    responses(
        (status = 200, description = "The statement", body = StatementResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn get(
    State(service): State<Arc<StatementService>>,
    actor: Actor,
    path: Result<Path<StatementPath>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let named = StatementPath::parsed(path)?;
    let card = CardKey::new(actor.user(), named.card_id());
    let found = service.get(card, named.closing()).await;
    let found = found.map_err(|error| refusal(&error))?;
    Ok(answer(&found))
}

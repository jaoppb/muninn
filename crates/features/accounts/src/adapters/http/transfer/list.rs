//! `GET /transfers` and `GET /accounts/{id}/transfers`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{FromRequestParts, Path, Query, State};
use axum::http::request::Parts;
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};

use super::TransferService;
use super::answers::TransferList;
use super::asked::Asked;
use super::refusal::refusal;
use crate::application::TransferQuery;
use crate::domain::AccountKey;

/// The cursor of a transfer list. Clients pass it back as they got it.
pub(super) mod cursor {
    use super::super::wire::id_in;
    use crate::application::TransferPosition;

    pub(in crate::adapters::http::transfer) fn write(position: TransferPosition) -> String {
        format!("{}_{}", position.date(), position.transfer_id())
    }

    pub(in crate::adapters::http::transfer) fn read(text: &str) -> Option<TransferPosition> {
        let (date, transfer_id) = text.split_once('_')?;
        let date = date.parse().ok()?;
        Some(TransferPosition::new(date, id_in(transfer_id)?))
    }
}

type Sent = Result<Query<Asked>, QueryRejection>;

/// What `actor` asks, refusing a parameter beyond those shared and `extra`.
fn asked(sent: Sent, actor: Actor, extra: &[&str]) -> Result<TransferQuery, Failure> {
    let sent = sent.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    let Query(asked) = sent?;
    asked.knowing(extra)?.query(actor.user())
}

/// The account the path names and what is asked of its transfers.
pub(super) struct OnAccount {
    key: AccountKey,
    query: TransferQuery,
}

impl<S: Send + Sync> FromRequestParts<S> for OnAccount {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        let account = path.ok().and_then(|Path(text)| super::wire::id_in(&text));
        let account = account.ok_or(ErrorCode::NotFound)?;
        let sent = Query::<Asked>::from_request_parts(parts, state).await;
        let query = asked(sent, actor, &[])?;
        let key = AccountKey::new(actor.user(), account);
        Ok(Self { key, query })
    }
}

/// The person's transfers, newest date first. The filters combine with AND.
#[utoipa::path(
    get,
    path = "/transfers",
    operation_id = "list_transfers",
    params(
        ("from" = Option<String>, Query, description = "First day, `YYYY-MM-DD`, included."),
        ("to" = Option<String>, Query, description = "Last day, included. Not before `from`."),
        ("accountId" = Option<Vec<String>>, Query, description = "From or to any of these accounts."),
        ("tagId" = Option<Vec<String>>, Query, description = "With any of these tags."),
        ("state" = Option<String>, Query, description = "`active` when absent, `voided`, or `all` for both."),
        ("search" = Option<String>, Query, description = "Found in the note, ignoring case, accents and extra spaces."),
        ("limit" = Option<u32>, Query, description = "How many, from 1 to 100. 50 when absent."),
        ("cursor" = Option<String>, Query, description = "The `next` of the page before."),
    ),
    responses(
        (status = 200, description = "One page", body = TransferList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn list(
    State(service): State<Arc<TransferService>>,
    actor: Actor,
    sent: Sent,
) -> Result<Json<TransferList>, Failure> {
    let query = asked(sent, actor, &["accountId"])?;
    let page = service.list(query).await;
    let page = page.map_err(|error| refusal(&error))?;
    Ok(Json(TransferList::from(&page)))
}

/// The transfers from or to one account, filtered as `/transfers` is.
#[utoipa::path(
    get,
    path = "/accounts/{id}/transfers",
    operation_id = "list_account_transfers",
    params(
        ("id" = String, Path, description = "The bank account, archived or not"),
        ("from" = Option<String>, Query, description = "First day, `YYYY-MM-DD`, included."),
        ("to" = Option<String>, Query, description = "Last day, included. Not before `from`."),
        ("tagId" = Option<Vec<String>>, Query, description = "With any of these tags."),
        ("state" = Option<String>, Query, description = "`active` when absent, `voided`, or `all` for both."),
        ("search" = Option<String>, Query, description = "Found in the note, ignoring case, accents and extra spaces."),
        ("limit" = Option<u32>, Query, description = "How many, from 1 to 100. 50 when absent."),
        ("cursor" = Option<String>, Query, description = "The `next` of the page before."),
    ),
    responses(
        (status = 200, description = "One page", body = TransferList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn list_of_account(
    State(service): State<Arc<TransferService>>,
    named: OnAccount,
) -> Result<Json<TransferList>, Failure> {
    let page = service.list_of_account(named.key, named.query).await;
    let page = page.map_err(|error| refusal(&error))?;
    Ok(Json(TransferList::from(&page)))
}

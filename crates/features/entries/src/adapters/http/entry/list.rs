//! `/entries` and `/accounts/{id}/entries`: the entries of both kinds together.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{FromRef, FromRequestParts, Path, Query, State};
use axum::http::request::Parts;
use muninn_core::ids::UserId;
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::super::EntryListService;
use super::super::refusal::{port, write};
use super::super::wire::item_id;
use super::asked::{Asked, KindParam, MethodParam, StateParam};
use super::wire::{CardFacts, EntryList, EntryResource};
use crate::application::{
    CardStatement, EntryPage, EntryQuery, EntryRefusal, ListedEntry, PageRefunds,
};
use crate::domain::{AccountId, RefundBalance};

type Sent = Result<Query<Asked>, QueryRejection>;

/// What `actor` asks, refusing a parameter beyond those shared and `extra`.
fn asked(sent: Sent, actor: Actor, extra: &[&str]) -> Result<EntryQuery, Failure> {
    let sent = sent.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    let Query(asked) = sent?;
    asked.knowing(extra)?.query(actor.user())
}

/// The account the path names and what is asked of its entries.
struct OnAccount {
    account: AccountId,
    query: EntryQuery,
}

impl<S: Send + Sync> FromRequestParts<S> for OnAccount {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        let account = path.ok().and_then(|Path(text)| item_id(&text));
        let account = account.ok_or(ErrorCode::NotFound)?;
        let sent = Query::<Asked>::from_request_parts(parts, state).await;
        let query = asked(sent, actor, &[])?;
        Ok(Self { account, query })
    }
}

/// A list refuses only an unknown account and a failed port.
fn refusal(error: &EntryRefusal) -> Failure {
    match error {
        EntryRefusal::Unknown => ErrorCode::NotFound.into(),
        EntryRefusal::Port(error) => port(error),
        EntryRefusal::Write(error) => write(error),
        EntryRefusal::State(_)
        | EntryRefusal::Reference(_)
        | EntryRefusal::StatementClosed
        | EntryRefusal::Refunded
        | EntryRefusal::PartTooSmall => ErrorCode::InternalError.into(),
    }
}

/// The statement a card expense is on.
async fn statement_of(
    service: &EntryListService,
    owner: UserId,
    found: &ListedEntry,
) -> Result<Option<CardStatement>, Failure> {
    let ListedEntry::Expense(expense) = found else {
        return Ok(None);
    };
    let statement = service.statement(owner, expense.entry().details()).await;
    statement.map_err(|error| refusal(&error))
}

/// What was refunded of `found`, when it is a card expense.
fn balance_of(refunds: &PageRefunds, found: &ListedEntry) -> Option<RefundBalance> {
    match found {
        ListedEntry::Expense(expense) => refunds.balance(expense),
        ListedEntry::Income(_) => None,
    }
}

/// The page with the statement and the refunds of each card expense.
async fn listed(
    service: &EntryListService,
    owner: UserId,
    page: &EntryPage,
) -> Result<EntryList, Failure> {
    let refunds = service.refunds(owner, page).await;
    let refunds = refunds.map_err(|error| refusal(&error))?;
    let mut items = Vec::new();
    for found in page.items() {
        let statement = statement_of(service, owner, found).await?;
        let card = CardFacts::new(statement, balance_of(&refunds, found));
        items.push(EntryResource::new(found, card)?);
    }
    Ok(EntryList::new(items, page))
}

/// The person's expenses and incomes, newest date first. The filters combine with AND.
#[utoipa::path(
    get,
    path = "/entries",
    operation_id = "list_entries",
    params(
        ("from" = Option<String>, Query, description = "First day, `YYYY-MM-DD`, included."),
        ("to" = Option<String>, Query, description = "Last day, included. Not before `from`."),
        ("accountId" = Option<Vec<String>>, Query, description = "Paid from any of these accounts or of the `cardId` cards."),
        ("cardId" = Option<Vec<String>>, Query, description = "Charged on any of these cards, or paid from an `accountId` account."),
        ("tagId" = Option<Vec<String>>, Query, description = "With any of these tags."),
        ("kind" = inline(Option<KindParam>), Query, description = "Both when absent."),
        ("state" = inline(Option<StateParam>), Query, description = "`active` when absent."),
        ("method" = inline(Option<Vec<MethodParam>>), Query, description = "Paid by any of these; `none` for the entries that record no method."),
        ("search" = Option<String>, Query, description = "Found in the place or source name or in the note, ignoring case, accents and extra spaces."),
        ("limit" = Option<u32>, Query, description = "How many, from 1 to 100. 50 when absent."),
        ("cursor" = Option<String>, Query, description = "The `next` of the page before."),
    ),
    responses(
        (status = 200, description = "One page", body = EntryList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn list(
    State(service): State<Arc<EntryListService>>,
    actor: Actor,
    sent: Sent,
) -> Result<Json<EntryList>, Failure> {
    let query = asked(sent, actor, &["accountId", "cardId"])?;
    let owner = query.owner();
    let page = service.page(query).await;
    let page = page.map_err(|error| refusal(&error))?;
    Ok(Json(listed(&service, owner, &page).await?))
}

/// The entries on one account, filtered as `/entries` is.
#[utoipa::path(
    get,
    path = "/accounts/{id}/entries",
    operation_id = "list_account_entries",
    params(
        ("id" = String, Path, description = "The bank account, archived or not"),
        ("from" = Option<String>, Query, description = "First day, `YYYY-MM-DD`, included."),
        ("to" = Option<String>, Query, description = "Last day, included. Not before `from`."),
        ("tagId" = Option<Vec<String>>, Query, description = "With any of these tags."),
        ("kind" = inline(Option<KindParam>), Query, description = "Both when absent."),
        ("state" = inline(Option<StateParam>), Query, description = "`active` when absent."),
        ("method" = inline(Option<Vec<MethodParam>>), Query, description = "Paid by any of these; `none` for the entries that record no method."),
        ("search" = Option<String>, Query, description = "Found in the place or source name or in the note, ignoring case, accents and extra spaces."),
        ("limit" = Option<u32>, Query, description = "How many, from 1 to 100. 50 when absent."),
        ("cursor" = Option<String>, Query, description = "The `next` of the page before."),
    ),
    responses(
        (status = 200, description = "One page", body = EntryList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
async fn list_of_account(
    State(service): State<Arc<EntryListService>>,
    named: OnAccount,
) -> Result<Json<EntryList>, Failure> {
    let owner = named.query.owner();
    let page = service.page_of_account(named.account, named.query).await;
    let page = page.map_err(|error| refusal(&error))?;
    Ok(Json(listed(&service, owner, &page).await?))
}

pub(in crate::adapters::http) fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<EntryListService>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(list))
        .routes(routes!(list_of_account))
}

//! The four actions on entries, the same for every kind. The handlers of a kind state its routes.

use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, ErrorCode, Failure, etag};
use serde::Serialize;

use super::extract::Seen;
use super::refusal::{Counterparty, refusal, refused};
use crate::adapters::AnyStandings;
use crate::adapters::sqlite::{SqliteEntries, SqliteEntryKind, SqliteTags};
use crate::application::{EntryBook, EntryRequest, ItemRepository};
use crate::domain::{EntryDetails, EntryId, EntryKey, EntryProfile};

/// A kind of entry as the API serves it.
pub(super) trait HttpEntry: SqliteEntryKind {
    /// Where its collection is, under the API root.
    const COLLECTION: &'static str;
    /// The words of its counterparty.
    const COUNTERPARTY: Counterparty;
    /// One entry, as answered.
    type Resource: Serialize + for<'found> From<&'found EntryProfile<Self>>;
}

/// The use cases of a kind, over the items `P` of its counterparties.
type Service<K, P> = EntryBook<SqliteEntries<K>, P, SqliteTags, AnyStandings>;

/// An entry as the answer to a request for it, with its `ETag`.
fn answer<K: HttpEntry>(found: &EntryProfile<K>) -> impl IntoResponse + use<K> {
    let headers = AppendHeaders([(header::ETAG, etag(found.version()))]);
    (headers, Json(K::Resource::from(found)))
}

/// The id a body names for the entry it creates.
pub(super) fn chosen(text: &str) -> Result<EntryId, Failure> {
    super::super::wire::item_id(text).ok_or_else(|| ErrorCode::InvalidRequest.naming("id"))
}

/// Registers the entry and answers it with where it is.
pub(super) async fn registered<K, P>(
    service: &Service<K, P>,
    request: (EntryRequest, EntryId),
    details: EntryDetails<K>,
) -> Result<impl IntoResponse + use<K, P>, Failure>
where
    K: HttpEntry,
    P: ItemRepository<Kind = K::Counterparty>,
{
    let (request, entry_id) = request;
    let found = service.register(request, details).await;
    let found = found.map_err(|error| refusal(&error, K::COUNTERPARTY))?;
    let location = format!("{API_BASE}/{}/{entry_id}", K::COLLECTION);
    let headers = AppendHeaders([(header::LOCATION, location)]);
    Ok((StatusCode::CREATED, headers, answer(&found)))
}

/// The person's entry.
pub(super) async fn shown<K, P>(
    service: &Service<K, P>,
    key: EntryKey,
) -> Result<impl IntoResponse + use<K, P>, Failure>
where
    K: HttpEntry,
    P: ItemRepository<Kind = K::Counterparty>,
{
    let found = service.get(key).await;
    let found = found.map_err(|error| refusal(&error, K::COUNTERPARTY))?;
    Ok(answer(&found))
}

/// Replaces the values of the entry.
pub(super) async fn amended<K, P>(
    service: &Service<K, P>,
    seen: Seen,
    details: EntryDetails<K>,
) -> Result<impl IntoResponse + use<K, P>, Failure>
where
    K: HttpEntry,
    P: ItemRepository<Kind = K::Counterparty>,
{
    let found = service.amend(seen.edit(), details).await;
    let found = found.map_err(|error| refused(&error, seen.precondition(), K::COUNTERPARTY))?;
    Ok(answer(&found))
}

/// Voids the entry.
pub(super) async fn voided<K, P>(
    service: &Service<K, P>,
    seen: Seen,
) -> Result<impl IntoResponse + use<K, P>, Failure>
where
    K: HttpEntry,
    P: ItemRepository<Kind = K::Counterparty>,
{
    let found = service.void(seen.edit()).await;
    let found = found.map_err(|error| refused(&error, seen.precondition(), K::COUNTERPARTY))?;
    Ok(answer(&found))
}

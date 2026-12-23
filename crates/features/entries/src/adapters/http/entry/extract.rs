//! What a handler takes from the request about an entry, besides its body.

use axum::extract::rejection::PathRejection;
use axum::extract::{FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use super::super::extract::Caller;
use super::super::wire::item_id;
use crate::application::{EntryEdit, EntryRequest};
use crate::domain::{EntryId, EntryKey};

/// This request, about the caller's entry `entry_id`.
pub(super) const fn request(caller: &Caller, entry_id: EntryId) -> EntryRequest {
    let key = EntryKey::new(caller.actor().user(), entry_id);
    EntryRequest::new(key, caller.correlation())
}

/// The entry the path names, as the actor sees it. No entry has an id that is not a UUID v7.
pub(super) fn key(
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<EntryKey, Failure> {
    let found = path.ok().and_then(|Path(text)| item_id(&text));
    found
        .map(|entry_id| EntryKey::new(actor.user(), entry_id))
        .ok_or_else(|| ErrorCode::NotFound.into())
}

/// A change to make, and how to answer when the entry has moved on.
pub(super) struct Seen {
    edit: EntryEdit,
    precondition: Precondition,
}

impl Seen {
    /// The change to make.
    pub(super) const fn edit(&self) -> EntryEdit {
        self.edit
    }

    /// The version the request stated, and how it stated it.
    pub(super) const fn precondition(&self) -> Precondition {
        self.precondition
    }
}

/// The entry an action is on, and the headers that may state the version it saw.
pub(super) struct Target {
    request: EntryRequest,
    headers: HeaderMap,
}

impl Target {
    /// The change the action makes, to the version the body field or `If-Match` states.
    pub(super) fn seen(&self, body: Option<u64>) -> Result<Seen, Failure> {
        let precondition = Precondition::stated(body, &self.headers)?;
        let edit = EntryEdit::new(self.request, precondition.version());
        Ok(Seen { edit, precondition })
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Target {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let caller = Caller::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        let key = key(caller.actor(), path)?;
        Ok(Self {
            request: request(&caller, key.entry_id()),
            headers: parts.headers.clone(),
        })
    }
}

//! What a handler takes from the request about a refund, besides its body.

use axum::extract::rejection::PathRejection;
use axum::extract::{FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use super::super::extract::Caller;
use super::super::wire::item_id;
use crate::application::{Amendment, RefundKey, RefundRequest};
use crate::domain::RefundId;

/// This request, about the caller's refund `refund_id`.
pub(super) const fn request(caller: &Caller, refund_id: RefundId) -> RefundRequest {
    let key = RefundKey::new(caller.actor().user(), refund_id);
    RefundRequest::new(key, caller.correlation())
}

/// The refund the path names, as the actor sees it. No refund has an id that is not a UUID v7.
pub(super) fn key(
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<RefundKey, Failure> {
    let found = path.ok().and_then(|Path(text)| item_id(&text));
    found
        .map(|refund_id| RefundKey::new(actor.user(), refund_id))
        .ok_or_else(|| ErrorCode::NotFound.into())
}

/// A change to make, and how to answer when the refund has moved on.
pub(super) struct Seen {
    edit: Amendment,
    precondition: Precondition,
}

impl Seen {
    pub(super) const fn edit(&self) -> Amendment {
        self.edit
    }

    pub(super) const fn precondition(&self) -> Precondition {
        self.precondition
    }
}

/// The refund an action is on, and the headers that may state the version it saw.
pub(super) struct Target {
    request: RefundRequest,
    headers: HeaderMap,
}

impl Target {
    /// The change the action makes, to the version the body field or `If-Match` states.
    pub(super) fn seen(&self, body: Option<u64>) -> Result<Seen, Failure> {
        let precondition = Precondition::stated(body, &self.headers)?;
        let edit = Amendment::new(self.request, precondition.version());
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
            request: request(&caller, key.refund_id()),
            headers: parts.headers.clone(),
        })
    }
}

//! What a handler takes from the request about a transfer, besides its body.

use axum::extract::rejection::PathRejection;
use axum::extract::{Extension, FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::ids::CorrelationId;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use super::wire::id_in;
use crate::application::{TransferEdit, TransferRequest};
use crate::domain::{TransferId, TransferKey};

/// The signed-in person and the request they make.
pub(super) struct Caller {
    actor: Actor,
    correlation: CorrelationId,
}

impl Caller {
    /// This request, about their transfer `transfer_id`.
    pub(super) const fn about(&self, transfer_id: TransferId) -> TransferRequest {
        let key = TransferKey::new(self.actor.user(), transfer_id);
        TransferRequest::new(key, self.correlation)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Caller {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let found = Extension::<CorrelationId>::from_request_parts(parts, state).await;
        let Extension(correlation) = found.map_err(|_| ErrorCode::InternalError)?;
        Ok(Self { actor, correlation })
    }
}

/// The transfer the path names, as the actor sees it. No transfer has an id that is not a UUID v7.
pub(super) fn key(
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<TransferKey, Failure> {
    let found = path.ok().and_then(|Path(text)| id_in(&text));
    found
        .map(|transfer_id| TransferKey::new(actor.user(), transfer_id))
        .ok_or_else(|| ErrorCode::NotFound.into())
}

/// A change to make, and how to answer when the transfer has moved on.
pub(super) struct Seen {
    edit: TransferEdit,
    precondition: Precondition,
}

impl Seen {
    pub(super) const fn edit(&self) -> TransferEdit {
        self.edit
    }

    pub(super) const fn precondition(&self) -> Precondition {
        self.precondition
    }
}

/// The transfer an action is on, and the headers that may state the version it saw.
pub(super) struct Target {
    request: TransferRequest,
    headers: HeaderMap,
}

impl Target {
    /// The change the action makes, to the version the body field or `If-Match` states.
    pub(super) fn seen(&self, body: Option<u64>) -> Result<Seen, Failure> {
        let precondition = Precondition::stated(body, &self.headers)?;
        let edit = TransferEdit::new(self.request, precondition.version());
        Ok(Seen { edit, precondition })
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Target {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let caller = Caller::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        let key = key(caller.actor, path)?;
        Ok(Self {
            request: caller.about(key.transfer_id()),
            headers: parts.headers.clone(),
        })
    }
}

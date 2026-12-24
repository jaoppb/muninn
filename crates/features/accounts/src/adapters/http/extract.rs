//! What a handler takes from the request besides its body.

use axum::extract::rejection::PathRejection;
use axum::extract::{Extension, FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::ids::CorrelationId;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use super::listing::account_id;
use crate::application::{Asking, Request};
use crate::domain::{AccountKey, BankAccountId};

/// The signed-in person and the request they make.
pub(super) struct Caller {
    actor: Actor,
    correlation: CorrelationId,
}

impl Caller {
    /// This request of theirs.
    pub(super) const fn asking(&self) -> Asking {
        Asking::new(self.actor.user(), self.correlation)
    }

    /// This request, about their account `account_id`.
    pub(super) const fn about(&self, account_id: BankAccountId) -> Request {
        Request::new(
            AccountKey::new(self.actor.user(), account_id),
            self.correlation,
        )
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

/// The account the path names, as the actor sees it. No account has an id that is not a UUID v7.
pub(super) fn key(
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<AccountKey, Failure> {
    let found = path.ok().and_then(|Path(text)| account_id(&text));
    found
        .map(|account_id| AccountKey::new(actor.user(), account_id))
        .ok_or_else(|| ErrorCode::NotFound.into())
}

/// The account an action is on, and the headers that may state the version it saw.
pub(super) struct Target {
    request: Request,
    headers: HeaderMap,
}

impl Target {
    pub(super) const fn request(&self) -> Request {
        self.request
    }

    /// The version the action saw, from the body field or `If-Match`.
    pub(super) fn seen(&self, body: Option<u64>) -> Result<Precondition, Failure> {
        Precondition::stated(body, &self.headers)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Target {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let caller = Caller::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        let key = key(caller.actor, path)?;
        Ok(Self {
            request: caller.about(key.account_id()),
            headers: parts.headers.clone(),
        })
    }
}

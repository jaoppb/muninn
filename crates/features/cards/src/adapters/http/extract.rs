//! What a handler takes from the request besides its body.

use axum::extract::rejection::PathRejection;
use axum::extract::{Extension, FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::ids::{CorrelationId, UserId};
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use super::wire::card_id;
use crate::application::Request;
use crate::domain::{CardKey, CreditCardId};

/// The signed-in person and the request they make.
pub(super) struct Caller {
    actor: Actor,
    correlation: CorrelationId,
}

impl Caller {
    /// The person.
    pub(super) const fn user(&self) -> UserId {
        self.actor.user()
    }

    pub(super) const fn actor(&self) -> Actor {
        self.actor
    }

    /// This request, about their card `card_id`.
    pub(super) const fn about(&self, card_id: CreditCardId) -> Request {
        Request::new(CardKey::new(self.actor.user(), card_id), self.correlation)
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

/// The card the path names, as the actor sees it. No card has an id that is not a UUID v7.
pub(super) fn key(
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<CardKey, Failure> {
    let found = path.ok().and_then(|Path(text)| card_id(&text));
    found
        .map(|card_id| CardKey::new(actor.user(), card_id))
        .ok_or_else(|| ErrorCode::NotFound.into())
}

/// The card an action is on, and the headers that may state the version it saw.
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
            request: caller.about(key.card_id()),
            headers: parts.headers.clone(),
        })
    }
}

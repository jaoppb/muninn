//! What a handler takes from the request besides its body.

use axum::extract::rejection::PathRejection;
use axum::extract::{Extension, FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::Uuid;
use muninn_core::ids::CorrelationId;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use crate::application::{RecurrenceChange, RecurrenceRequest};
use crate::domain::{RecurrenceId, RecurrenceKey};

/// The signed-in person and the request they make.
pub(super) struct Caller {
    actor: Actor,
    correlation: CorrelationId,
}

impl Caller {
    pub(super) const fn actor(&self) -> Actor {
        self.actor
    }

    /// This request, about their recurrence `recurrence_id`.
    pub(super) const fn about(&self, recurrence_id: RecurrenceId) -> RecurrenceRequest {
        let key = RecurrenceKey::new(self.actor.user(), recurrence_id);
        RecurrenceRequest::new(key, self.correlation)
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

/// The id in `text`, if it is a UUID v7.
pub(super) fn uuid(text: &str) -> Option<Uuid> {
    let parsed = Uuid::parse_str(text).ok();
    parsed.filter(|found| found.get_version_num() == 7)
}

/// The recurrence the path names, as the actor sees it. None has an id that is not a UUID v7.
pub(super) fn key(
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<RecurrenceKey, Failure> {
    let found = path.ok().and_then(|Path(text)| uuid(&text));
    found
        .map(|found| RecurrenceKey::new(actor.user(), found.into()))
        .ok_or_else(|| ErrorCode::NotFound.into())
}

/// The recurrence a change is on, and the headers that state the version it saw.
pub(super) struct Target {
    request: RecurrenceRequest,
    headers: HeaderMap,
}

impl Target {
    /// The version `If-Match` states, with how to answer a stale one.
    pub(super) fn seen(&self) -> Result<Precondition, Failure> {
        Precondition::required(&self.headers)
    }

    /// The change at the version `seen`.
    pub(super) const fn change(&self, seen: Precondition) -> RecurrenceChange {
        RecurrenceChange::new(self.request, seen.version())
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Target {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let caller = Caller::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        let key = key(caller.actor, path)?;
        Ok(Self {
            request: caller.about(key.recurrence_id()),
            headers: parts.headers.clone(),
        })
    }
}

/// The recurrence the path names, as the caller sees it.
pub(super) struct Named(RecurrenceKey);

impl Named {
    pub(super) const fn key(&self) -> RecurrenceKey {
        self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Named {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        key(actor, path).map(Self)
    }
}

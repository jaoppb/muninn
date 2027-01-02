//! What a handler takes from the request besides its body.

use std::sync::Arc;

use axum::extract::{Extension, FromRef, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::calendar::TimeZone;
use muninn_core::ids::CorrelationId;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use super::PreferenceService;
use super::snapshot::RegisteredLocale;
use crate::application::{Choosing, Picking};
use crate::domain::DisplayEvent;

/// The signed-in person changing a preference, and the version they say they have seen.
pub(super) struct Writer {
    actor: Actor,
    correlation: CorrelationId,
    headers: HeaderMap,
}

impl Writer {
    /// The request for `zone`, refused without a usable `If-Match`.
    pub(super) fn choosing(&self, zone: Option<TimeZone>) -> Result<Choosing, Failure> {
        let seen = Precondition::since_unchanged(&self.headers)?;
        let asked = Choosing::new(self.actor.user(), self.correlation, zone);
        Ok(asked.having_seen(seen))
    }

    /// The request for what `event` chooses, refused without a usable `If-Match`.
    pub(super) fn picking(&self, event: DisplayEvent) -> Result<Picking, Failure> {
        let seen = Precondition::since_unchanged(&self.headers)?;
        let asked = Picking::new(self.actor.user(), self.correlation, event);
        Ok(asked.having_seen(seen))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Writer {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let found = Extension::<CorrelationId>::from_request_parts(parts, state).await;
        let Extension(correlation) = found.map_err(|_| ErrorCode::InternalError)?;
        Ok(Self {
            actor,
            correlation,
            headers: parts.headers.clone(),
        })
    }
}

/// The use cases, and the language to show until the person chooses one.
pub(super) struct Localized {
    service: Arc<PreferenceService>,
    registered: RegisteredLocale,
}

impl Localized {
    pub(super) fn service(&self) -> &PreferenceService {
        &self.service
    }

    pub(super) const fn registered(&self) -> RegisteredLocale {
        self.registered
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Localized
where
    Arc<PreferenceService>: FromRef<S>,
{
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let found = Extension::<RegisteredLocale>::from_request_parts(parts, state).await;
        let Extension(registered) = found.map_err(|_| ErrorCode::InternalError)?;
        Ok(Self {
            service: FromRef::from_ref(state),
            registered,
        })
    }
}

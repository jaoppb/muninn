//! What a handler takes from the request besides its body.

use axum::extract::{Extension, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::calendar::TimeZone;
use muninn_core::ids::CorrelationId;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use crate::application::Choosing;

/// The signed-in person changing their zone, and the version they say they have seen.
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

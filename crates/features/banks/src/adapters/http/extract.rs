//! What a handler takes from the request besides its body.

use axum::extract::rejection::PathRejection;
use axum::extract::{Extension, FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::ids::CorrelationId;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use super::wire::bank_id;
use crate::application::{Asking, Request};

/// The signed-in person and the request they make.
pub(super) struct Caller(Asking);

impl Caller {
    pub(super) const fn asking(&self) -> Asking {
        self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Caller {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let found = Extension::<CorrelationId>::from_request_parts(parts, state).await;
        let Extension(correlation) = found.map_err(|_| ErrorCode::InternalError)?;
        Ok(Self(Asking::new(actor.user(), correlation)))
    }
}

/// The request about the bank the path names. No bank has an id that is neither a UUID v7 nor
/// the v5 of a known one.
pub(super) fn about(
    caller: &Caller,
    path: Result<Path<String>, PathRejection>,
) -> Result<Request, Failure> {
    let found = path.ok().and_then(|Path(text)| bank_id(&text));
    found
        .map(|bank_id| Request::new(caller.asking(), bank_id))
        .ok_or_else(|| ErrorCode::NotFound.into())
}

/// The bank an action is on, and the headers that may state the version it saw.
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
        Ok(Self {
            request: about(&caller, path)?,
            headers: parts.headers.clone(),
        })
    }
}

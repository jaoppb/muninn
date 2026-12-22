//! Who is making the request. The server's gate authenticates every route that is not public.

use std::future::{Future, ready};

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use muninn_core::ids::UserId;

use super::ErrorCode;

/// The signed-in user a command or query acts for.
///
/// A handler takes it as an argument. Without an authenticated request it answers 401, so a
/// public route cannot get one by mistake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Actor(UserId);

impl Actor {
    /// The user the gate authenticated.
    #[must_use]
    pub const fn new(user: UserId) -> Self {
        Self(user)
    }

    /// Their id.
    #[must_use]
    pub const fn user(self) -> UserId {
        self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Actor {
    type Rejection = ErrorCode;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, ErrorCode>> + Send {
        let actor = parts.extensions.get::<Self>().copied();
        ready(actor.ok_or(ErrorCode::Unauthenticated))
    }
}

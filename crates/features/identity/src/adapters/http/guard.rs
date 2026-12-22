//! What the server's gate asks of identity before a handler runs.

use axum::http::{HeaderMap, HeaderValue};
use muninn_shared::http::{ClientAddress, ErrorCode, Failure};

use super::Service;
use super::cookie;
use super::refusal::{refusal, refused};
use crate::application::Live;
use crate::domain::ClientKey;

/// The live session of the request's cookie, which counts as a use of it.
///
/// # Errors
///
/// `unauthenticated` without one.
pub async fn authenticate(service: &Service, headers: &HeaderMap) -> Result<Live, Failure> {
    let token = cookie::token(headers);
    let token = token.ok_or_else(|| Failure::from(ErrorCode::Unauthenticated))?;
    let live = service.current(&token).await;
    live.map_err(|error| refusal(&error))
}

/// Counts a registration attempt, before the request is read.
///
/// # Errors
///
/// `too_many_requests` when the client is over its limit.
pub fn admit_registration(service: &Service, client: ClientAddress) -> Result<(), Failure> {
    let admitted = service.admit_registration(ClientKey::new(client.network()));
    admitted.map_err(|error| refused(&error, client))
}

/// The `Set-Cookie` value that makes the browser drop its session.
#[must_use]
pub fn clearing_cookie() -> Option<HeaderValue> {
    HeaderValue::from_str(&cookie::cleared()).ok()
}

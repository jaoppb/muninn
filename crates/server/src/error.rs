//! What the server itself answers: no route, wrong method, panic.

use std::any::Any;

use axum::response::{IntoResponse, Response};
use muninn_shared::http::ErrorCode;

pub(super) async fn not_found() -> ErrorCode {
    ErrorCode::NotFound
}

pub(super) async fn method_not_allowed() -> ErrorCode {
    ErrorCode::MethodNotAllowed
}

/// Answers a panicking handler. The panic itself is logged by the panic hook.
pub(super) fn panicked(_payload: Box<dyn Any + Send>) -> Response {
    ErrorCode::InternalError.into_response()
}

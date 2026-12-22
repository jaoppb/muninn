//! The uniform error body: a stable `code` plus parameters, never prose.

use std::any::Any;
use std::collections::BTreeMap;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// The machine-readable reason of a failed request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// No route matches the path.
    NotFound,
    /// The path exists but not for this method.
    MethodNotAllowed,
    /// The server failed.
    InternalError,
    /// The server cannot do its work right now.
    Unavailable,
}

impl ErrorCode {
    const fn status(self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    code: ErrorCode,
    params: BTreeMap<&'static str, String>,
}

impl IntoResponse for ErrorCode {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            code: self,
            params: BTreeMap::new(),
        };
        (self.status(), Json(body)).into_response()
    }
}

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

//! How a refused request is answered.

use axum::Json;
use axum::http::HeaderValue;
use axum::http::header::RETRY_AFTER;
use axum::response::{IntoResponse, Response};

use super::{ErrorBody, ErrorCode};

impl IntoResponse for ErrorBody {
    fn into_response(self) -> Response {
        let wait = self.wait;
        let mut response = (self.code.status(), Json(self)).into_response();
        let retry = wait.map(|seconds| (RETRY_AFTER, HeaderValue::from(seconds)));
        response.headers_mut().extend(retry);
        response
    }
}

impl IntoResponse for ErrorCode {
    fn into_response(self) -> Response {
        ErrorBody::from(self).into_response()
    }
}

impl ErrorBody {
    /// The same refusal, naming `field` as the one at fault.
    #[must_use]
    pub fn renamed(&self, field: &str) -> Self {
        self.code.naming(field)
    }
}

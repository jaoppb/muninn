//! The uniform error body: a stable `code` plus parameters, never prose.

use std::collections::BTreeMap;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

/// The machine-readable reason of a failed request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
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
    /// The request cannot be read.
    InvalidRequest,
    /// The email and password do not match a user.
    InvalidCredentials,
    /// There is no live session.
    Unauthenticated,
    /// Registration is closed.
    RegistrationClosed,
    /// The first registration needs the setup token.
    InvalidSetupToken,
    /// Another user has this email.
    EmailTaken,
    /// A record with this id exists.
    AlreadyExists,
    /// The email is not an address.
    InvalidEmail,
    /// The password is shorter than 12 characters.
    PasswordTooShort,
    /// The password is longer than 128 characters.
    PasswordTooLong,
    /// The password is the email.
    PasswordIsEmail,
}

impl ErrorCode {
    const fn status(self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::InvalidRequest => StatusCode::BAD_REQUEST,
            Self::InvalidCredentials | Self::Unauthenticated => StatusCode::UNAUTHORIZED,
            Self::RegistrationClosed | Self::InvalidSetupToken => StatusCode::FORBIDDEN,
            Self::EmailTaken | Self::AlreadyExists => StatusCode::CONFLICT,
            Self::InvalidEmail
            | Self::PasswordTooShort
            | Self::PasswordTooLong
            | Self::PasswordIsEmail => StatusCode::UNPROCESSABLE_ENTITY,
        }
    }

    /// This code, naming the request field at fault.
    #[must_use]
    pub fn naming(self, field: &str) -> Failure {
        let mut failure = Failure::from(self);
        failure.params.insert("field", field.to_owned());
        failure
    }
}

/// The body of every failed request.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    /// Why the request failed.
    code: ErrorCode,
    /// Values the client needs to explain the failure, such as the field at fault.
    params: BTreeMap<&'static str, String>,
}

/// A refused request, ready to be answered.
pub type Failure = ErrorBody;

impl From<ErrorCode> for ErrorBody {
    fn from(code: ErrorCode) -> Self {
        Self {
            code,
            params: BTreeMap::new(),
        }
    }
}

impl IntoResponse for ErrorBody {
    fn into_response(self) -> Response {
        (self.code.status(), Json(self)).into_response()
    }
}

impl IntoResponse for ErrorCode {
    fn into_response(self) -> Response {
        ErrorBody::from(self).into_response()
    }
}

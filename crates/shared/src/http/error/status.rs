//! The HTTP status of each code.

use axum::http::StatusCode;

use super::ErrorCode;

impl ErrorCode {
    pub(super) const fn status(self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::InvalidRequest | Self::FieldNotAccepted => StatusCode::BAD_REQUEST,
            Self::InvalidCredentials | Self::Unauthenticated => StatusCode::UNAUTHORIZED,
            Self::RegistrationClosed
            | Self::InvalidSetupToken
            | Self::OriginRefused
            | Self::InvalidCsrfToken => StatusCode::FORBIDDEN,
            Self::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::PreconditionFailed => StatusCode::PRECONDITION_FAILED,
            Self::PreconditionRequired => StatusCode::PRECONDITION_REQUIRED,
            other => other.refused_record_status(),
        }
    }

    /// A conflict with what is stored, or else a rule of the domain.
    const fn refused_record_status(self) -> StatusCode {
        use ErrorCode::{
            AlreadyExists, EmailTaken, EntryVoided, NameTaken, NextStatementPaid, PaymentVoided,
            RecurrenceAlreadyPaused, RecurrenceEnded, RecurrenceNotPaused, RefundVoided,
            TransferVoided, VersionConflict,
        };
        match self {
            EmailTaken
            | AlreadyExists
            | VersionConflict
            | NameTaken
            | EntryVoided
            | TransferVoided
            | PaymentVoided
            | RefundVoided
            | NextStatementPaid
            | RecurrenceAlreadyPaused
            | RecurrenceNotPaused
            | RecurrenceEnded => StatusCode::CONFLICT,
            other if other.is_settled_occurrence() => StatusCode::CONFLICT,
            _ => StatusCode::UNPROCESSABLE_ENTITY,
        }
    }

    /// Whether it refuses a change for where an occurrence stands.
    const fn is_settled_occurrence(self) -> bool {
        matches!(
            self,
            Self::OccurrenceConfirmed | Self::OccurrenceSkipped | Self::OccurrenceNotSkipped
        )
    }
}

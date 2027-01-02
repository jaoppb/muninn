//! From a refused use case to an error body. Causes are logged and never returned.

use std::error::Error as _;

use muninn_shared::http::{ErrorCode, Failure};

use crate::application::{PortError, PreferenceRefusal, WriteError};

/// The answer to a store that failed.
pub(super) fn port(error: &PortError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "preferences failed");
    let code = match error {
        PortError::Busy(_) => ErrorCode::Unavailable,
        PortError::Failed(_) => ErrorCode::InternalError,
    };
    code.into()
}

/// The answer to `error`.
pub(super) fn refusal(error: &PreferenceRefusal) -> Failure {
    match error {
        PreferenceRefusal::Write(WriteError::Stale) => ErrorCode::PreconditionFailed.into(),
        PreferenceRefusal::Write(WriteError::Port(error)) | PreferenceRefusal::Port(error) => {
            port(error)
        }
    }
}

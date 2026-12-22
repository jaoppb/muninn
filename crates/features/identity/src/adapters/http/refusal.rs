//! From a refused use case to an error body. Causes are logged and never returned.

use std::error::Error;

use muninn_shared::http::{ErrorCode, Failure};

use crate::application::{IdentityError, PortError, RegisterError};
use crate::domain::WeakPassword;

fn port(error: &PortError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "identity failed");
    let code = match error {
        PortError::Busy(_) => ErrorCode::Unavailable,
        PortError::Failed(_) => ErrorCode::InternalError,
    };
    code.into()
}

fn password(rule: WeakPassword) -> Failure {
    let code = match rule {
        WeakPassword::TooShort => ErrorCode::PasswordTooShort,
        WeakPassword::TooLong => ErrorCode::PasswordTooLong,
        WeakPassword::IsEmail => ErrorCode::PasswordIsEmail,
    };
    code.naming("password")
}

fn registration(error: &RegisterError) -> Failure {
    match error {
        RegisterError::IdTaken => ErrorCode::AlreadyExists.naming("id"),
        RegisterError::EmailTaken => ErrorCode::EmailTaken.naming("email"),
        RegisterError::Port(error) => port(error),
    }
}

/// The answer to `error`.
pub(super) fn refusal(error: &IdentityError) -> Failure {
    match error {
        IdentityError::Email(_) => ErrorCode::InvalidEmail.naming("email"),
        IdentityError::Password(rule) => password(*rule),
        IdentityError::RegistrationClosed => ErrorCode::RegistrationClosed.into(),
        IdentityError::InvalidSetupToken => ErrorCode::InvalidSetupToken.naming("setupToken"),
        IdentityError::Register(error) => registration(error),
        IdentityError::InvalidCredentials => ErrorCode::InvalidCredentials.into(),
        IdentityError::Unauthenticated | IdentityError::UnknownUser => {
            ErrorCode::Unauthenticated.into()
        }
        IdentityError::Port(error) => port(error),
    }
}

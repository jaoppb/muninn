//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

use crate::domain::{InvalidEmail, Wait, WeakPassword};

/// A repository or hasher that failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Likely to pass: the client may retry.
    #[error("the identity store is busy")]
    Busy(#[source] Cause),
    /// Anything else.
    #[error("the identity store failed")]
    Failed(#[source] Cause),
}

/// Marks a cause as temporary.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("busy")]
pub struct Busy;

/// Why a new user was not stored.
#[derive(Debug, thiserror::Error)]
pub enum RegisterError {
    /// The id is taken.
    #[error("a user with this id exists")]
    IdTaken,
    /// The email is taken.
    #[error("another user has this email")]
    EmailTaken,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why a use case refused.
#[derive(Debug, thiserror::Error)]
pub enum IdentityError {
    /// Not an address.
    #[error(transparent)]
    Email(#[from] InvalidEmail),
    /// The password breaks a rule.
    #[error(transparent)]
    Password(#[from] WeakPassword),
    /// Registration is closed.
    #[error("registration is closed")]
    RegistrationClosed,
    /// The first registration came without the setup token.
    #[error("the setup token is missing or wrong")]
    InvalidSetupToken,
    /// The user could not be stored.
    #[error(transparent)]
    Register(#[from] RegisterError),
    /// Unknown email or wrong password; which one is never said.
    #[error("the email and password do not match a user")]
    InvalidCredentials,
    /// Too many attempts.
    #[error("too many attempts")]
    Throttled(Wait),
    /// No live session.
    #[error("there is no live session")]
    Unauthenticated,
    /// The operator named an email no user has.
    #[error("no user has this email")]
    UnknownUser,
    /// The store or the hasher.
    #[error(transparent)]
    Port(#[from] PortError),
}

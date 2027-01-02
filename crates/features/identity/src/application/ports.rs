//! What the use cases need from the outside.

use std::future::Future;

use muninn_core::calendar::Instant;
use muninn_core::ids::UserId;

use super::error::{PortError, RegisterError};
use super::requests::{NewUser, PasswordChange, Rehash, Verified};
use crate::domain::{
    CsrfMask, CsrfToken, Email, Password, PasswordHash, Session, SessionToken, SetupToken,
    TokenDigest, UserProfile,
};

/// Users and their credentials.
pub trait Users: Send + Sync + 'static {
    /// The user with this email.
    fn by_email(
        &self,
        email: &Email,
    ) -> impl Future<Output = Result<Option<UserProfile>, PortError>> + Send;

    /// The user with this id.
    fn by_id(
        &self,
        user_id: UserId,
    ) -> impl Future<Output = Result<Option<UserProfile>, PortError>> + Send;

    /// Whether any user exists.
    fn any(&self) -> impl Future<Output = Result<bool, PortError>> + Send;

    /// Stores the event and the hash together, or nothing.
    fn register(&self, user: NewUser) -> impl Future<Output = Result<(), RegisterError>> + Send;

    /// Stores the event, replaces the hash and ends every session of the user, together.
    fn change_password(
        &self,
        change: PasswordChange,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    /// The user's password hash.
    fn password_of(
        &self,
        user_id: UserId,
    ) -> impl Future<Output = Result<Option<PasswordHash>, PortError>> + Send;

    /// Replaces the hash, unless it changed meanwhile. No event: the password is the same.
    fn rehash(&self, rehash: Rehash) -> impl Future<Output = Result<(), PortError>> + Send;
}

/// Sessions, kept by the digest of their token.
pub trait Sessions: Send + Sync + 'static {
    /// Stores the session if the password it was opened with is still the user's, and says
    /// whether it did: a reset that happened meanwhile must not be survived.
    fn open(&self, verified: Verified) -> impl Future<Output = Result<bool, PortError>> + Send;

    /// The session of this digest, live or not.
    fn find(
        &self,
        digest: TokenDigest,
    ) -> impl Future<Output = Result<Option<Session>, PortError>> + Send;

    /// Records a use at `seen`.
    fn touch(
        &self,
        digest: TokenDigest,
        seen: Instant,
    ) -> impl Future<Output = Result<(), PortError>> + Send;

    /// Deletes the session.
    fn end(&self, digest: TokenDigest) -> impl Future<Output = Result<(), PortError>> + Send;
}

/// Whether a password matches a hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// It does.
    Match,
    /// It does, but the hash is weaker than the current parameters.
    Outdated,
    /// It does not.
    Mismatch,
}

/// The password hash function.
pub trait Hasher: Send + Sync + 'static {
    /// A new hash with a new salt.
    fn hash(
        &self,
        password: Password,
    ) -> impl Future<Output = Result<PasswordHash, PortError>> + Send;

    /// Checks a password against a hash.
    fn verify(
        &self,
        password: Password,
        hash: PasswordHash,
    ) -> impl Future<Output = Result<Verdict, PortError>> + Send;
}

/// The server secret mixed into every password hash.
pub trait Pepper: Send + Sync + 'static {
    /// Its bytes.
    fn bytes(&self) -> &[u8];
}

/// Random secrets and their digests.
pub trait Secrets: Send + Sync + 'static {
    /// 256 random bits.
    ///
    /// # Errors
    ///
    /// When the system has no randomness.
    fn session_token(&self) -> Result<SessionToken, PortError>;

    /// The SHA-256 of a token.
    fn digest(&self, secret: &str) -> TokenDigest;

    /// 256 random bits.
    ///
    /// # Errors
    ///
    /// When the system has no randomness.
    fn csrf_token(&self) -> Result<CsrfToken, PortError>;

    /// A mask for a CSRF token.
    ///
    /// # Errors
    ///
    /// When the system has no randomness.
    fn csrf_mask(&self) -> Result<CsrfMask, PortError>;

    /// Whether two secrets are equal, in a time that does not depend on where they differ.
    fn same(&self, one: &[u8], other: &[u8]) -> bool;

    /// A password for the operator to hand over.
    ///
    /// # Errors
    ///
    /// When the system has no randomness.
    fn password(&self) -> Result<Password, PortError>;

    /// A token for the first registration.
    ///
    /// # Errors
    ///
    /// When the system has no randomness.
    fn setup_token(&self) -> Result<SetupToken, PortError>;
}

//! Signing in: one answer for an unknown email and a wrong password, at the same cost.

use muninn_core::ids::UserId;

use super::error::{IdentityError, PortError};
use super::ports::{Hasher, Sessions, Users, Verdict};
use super::requests::{Rehash, Verified};
use super::service::Identity;
use crate::domain::{Email, Password, PasswordHash, Session, SessionToken, UserProfile};

/// A new session and its user.
#[derive(Debug, Clone)]
pub struct SignedIn {
    token: SessionToken,
    user: UserProfile,
}

impl SignedIn {
    /// The token for the cookie.
    #[must_use]
    pub const fn token(&self) -> &SessionToken {
        &self.token
    }

    /// Who signed in.
    #[must_use]
    pub const fn user(&self) -> &UserProfile {
        &self.user
    }
}

/// The hash a password was checked against, and whose it is.
struct Stored {
    user: UserId,
    hash: PasswordHash,
}

/// The user an email names, and the hash to check: the decoy when there is none.
struct Candidate {
    user: Option<UserProfile>,
    hash: PasswordHash,
}

impl<R: Users + Sessions, H: Hasher> Identity<R, H> {
    /// Opens a new session.
    ///
    /// # Errors
    ///
    /// [`IdentityError::InvalidCredentials`] for an unknown email and for a wrong password.
    pub async fn sign_in(&self, email: &str, password: String) -> Result<SignedIn, IdentityError> {
        let password = Password::submitted(password);
        let password = password.ok_or(IdentityError::InvalidCredentials)?;
        let candidate = self.candidate(email).await?;
        let verdict = self
            .passwords()
            .hasher()
            .verify(password.clone(), candidate.hash.clone());
        let verdict = verdict.await?;
        let user = candidate.user.filter(|_| verdict != Verdict::Mismatch);
        let user = user.ok_or(IdentityError::InvalidCredentials)?;
        let checked = Stored {
            user: user.user_id(),
            hash: candidate.hash,
        };
        let hash = match verdict {
            Verdict::Outdated => self.strengthen(password, checked).await?,
            _ => checked.hash,
        };
        self.open_session(user, hash).await
    }

    async fn candidate(&self, email: &str) -> Result<Candidate, PortError> {
        let user = match Email::parse(email) {
            Ok(email) => self.repository().by_email(&email).await?,
            Err(_) => None,
        };
        let stored = match &user {
            Some(user) => self.repository().password_of(user.user_id()).await?,
            None => None,
        };
        Ok(Candidate {
            user: user.filter(|_| stored.is_some()),
            hash: stored.unwrap_or_else(|| self.passwords().decoy().clone()),
        })
    }

    async fn strengthen(
        &self,
        password: Password,
        stale: Stored,
    ) -> Result<PasswordHash, PortError> {
        let new = self.passwords().hasher().hash(password).await?;
        let rehash = Rehash::new(stale.user, stale.hash, new.clone());
        self.repository().rehash(rehash).await?;
        Ok(new)
    }

    async fn open_session(
        &self,
        user: UserProfile,
        hash: PasswordHash,
    ) -> Result<SignedIn, IdentityError> {
        let token = self.tools().secrets().session_token()?;
        let digest = self.tools().secrets().digest(token.expose());
        let session = Session::open(user.user_id(), digest, self.tools().clock().now());
        let opened = self.repository().open(Verified::new(session, hash)).await?;
        opened
            .then_some(SignedIn { token, user })
            .ok_or(IdentityError::InvalidCredentials)
    }
}

//! Signing in: one answer for an unknown email and a wrong password, at the same cost.

use std::fmt;

use muninn_core::ids::UserId;

use super::error::{IdentityError, PortError};
use super::ports::{Hasher, Sessions, Users, Verdict};
use super::requests::{Rehash, Verified};
use super::service::Identity;
use super::throttle::Keys;
use crate::domain::{
    ClientKey, CsrfToken, Email, Password, PasswordHash, Proposal, Session, SessionKeys,
    SessionToken, UserProfile,
};

/// A sign-in as submitted, and where it came from.
#[derive(Debug, Clone)]
pub struct Attempt {
    email: Proposed,
    password: Proposal,
    client: ClientKey,
}

/// An email as typed, which may be no address at all.
#[derive(Clone)]
struct Proposed(String);

impl fmt::Debug for Proposed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Proposed(redacted)")
    }
}

impl Attempt {
    /// `email` and `password` as sent by `client`.
    #[must_use]
    pub const fn new(email: String, password: Proposal, client: ClientKey) -> Self {
        Self {
            email: Proposed(email),
            password,
            client,
        }
    }
}

/// A new session and its user.
#[derive(Debug, Clone)]
pub struct SignedIn {
    token: SessionToken,
    csrf: CsrfToken,
    user: UserProfile,
}

impl SignedIn {
    /// The token for the cookie.
    #[must_use]
    pub const fn token(&self) -> &SessionToken {
        &self.token
    }

    /// The token state-changing requests carry.
    #[must_use]
    pub const fn csrf(&self) -> CsrfToken {
        self.csrf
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
    /// Opens a new session, unless the client or the email has failed too often.
    ///
    /// # Errors
    ///
    /// [`IdentityError::InvalidCredentials`] for an unknown email and for a wrong password, and
    /// [`IdentityError::Throttled`] whether or not the email exists.
    pub async fn sign_in(&self, attempt: Attempt) -> Result<SignedIn, IdentityError> {
        let keys = self.keys(&attempt);
        let now = self.tools().clock().now();
        let throttle = self.gate().throttle();
        throttle
            .admit_sign_in(keys, now)
            .map_err(IdentityError::Throttled)?;
        let signed_in = self.judge(attempt).await;
        match &signed_in {
            Ok(_) => throttle.succeeded(keys),
            Err(IdentityError::InvalidCredentials) => (),
            Err(_) => throttle.unjudged(keys),
        }
        signed_in
    }

    /// The email is counted in its normal form, or as typed when it is not an address.
    fn keys(&self, attempt: &Attempt) -> Keys {
        let typed = &attempt.email.0;
        let normal = Email::parse(typed).map_or_else(
            |_| typed.trim().to_lowercase(),
            |email| email.as_str().to_owned(),
        );
        Keys::new(attempt.client, self.tools().secrets().digest(&normal))
    }

    async fn judge(&self, attempt: Attempt) -> Result<SignedIn, IdentityError> {
        let password = attempt.password.submitted();
        let password = password.ok_or(IdentityError::InvalidCredentials)?;
        let candidate = self.candidate(&attempt.email.0).await?;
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
        let csrf = self.tools().secrets().csrf_token()?;
        let keys = SessionKeys::new(digest, csrf);
        let session = Session::open(user.user_id(), keys, self.tools().clock().now());
        let opened = self.repository().open(Verified::new(session, hash)).await?;
        opened
            .then_some(SignedIn { token, csrf, user })
            .ok_or(IdentityError::InvalidCredentials)
    }
}

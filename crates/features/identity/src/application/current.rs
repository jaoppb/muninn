//! Who a session token belongs to, and ending it. `crates/server` and #12 authenticate with this.

use super::error::IdentityError;
use super::ports::{Sessions, Users};
use super::service::Identity;
use crate::domain::{CsrfToken, Session, SessionToken, UserProfile};

/// A live session and whose it is.
#[derive(Debug, Clone)]
pub struct Live {
    session: Session,
    user: UserProfile,
}

impl Live {
    /// The session.
    #[must_use]
    pub const fn session(&self) -> &Session {
        &self.session
    }

    /// Its user.
    #[must_use]
    pub const fn user(&self) -> &UserProfile {
        &self.user
    }
}

impl<R: Users + Sessions, H: Send + Sync> Identity<R, H> {
    /// Whether `presented` is the CSRF token of the session, masked.
    #[must_use]
    pub fn csrf_matches(&self, live: &Live, presented: &str) -> bool {
        let expected = live.session.csrf();
        let secrets = self.tools().secrets();
        let presented = CsrfToken::unmasked(presented);
        presented.is_some_and(|presented| secrets.same(expected.bytes(), presented.bytes()))
    }

    /// The text of a CSRF token for one answer, under a mask of its own.
    ///
    /// # Errors
    ///
    /// [`IdentityError::Port`] when the system has no randomness.
    pub fn masked(&self, csrf: CsrfToken) -> Result<String, IdentityError> {
        Ok(csrf.masked(self.tools().secrets().csrf_mask()?))
    }

    /// The live session of a token, which counts as a use of it.
    ///
    /// # Errors
    ///
    /// [`IdentityError::Unauthenticated`] for an unknown or expired token.
    pub async fn current(&self, token: &SessionToken) -> Result<Live, IdentityError> {
        let digest = self.tools().secrets().digest(token.expose());
        let session = self.repository().find(digest).await?;
        let session = session.ok_or(IdentityError::Unauthenticated)?;
        self.used(session).await?;
        let user = self.repository().by_id(session.user()).await?;
        let user = user.ok_or(IdentityError::Unauthenticated)?;
        Ok(Live { session, user })
    }

    /// Counts a use of a live session and deletes an expired one.
    async fn used(&self, session: Session) -> Result<(), IdentityError> {
        let now = self.tools().clock().now();
        match session.is_live(now).then_some(session.digest()) {
            Some(digest) => Ok(self.repository().touch(digest, now).await?),
            None => self.expired(session).await,
        }
    }

    async fn expired(&self, session: Session) -> Result<(), IdentityError> {
        self.repository().end(session.digest()).await?;
        Err(IdentityError::Unauthenticated)
    }

    /// Ends a live session and says whose it was.
    ///
    /// # Errors
    ///
    /// As [`Identity::current`].
    pub async fn sign_out(&self, token: &SessionToken) -> Result<UserProfile, IdentityError> {
        let live = self.current(token).await?;
        self.repository().end(live.session.digest()).await?;
        Ok(live.user)
    }
}

//! Who a session token belongs to, and ending it. `crates/server` and #12 authenticate with this.

use super::error::IdentityError;
use super::ports::{Sessions, Users};
use super::service::Identity;
use crate::domain::{Session, SessionToken, UserProfile};

impl<R: Users + Sessions, H: Send + Sync> Identity<R, H> {
    /// The user of a live session, which counts as a use of it.
    ///
    /// # Errors
    ///
    /// [`IdentityError::Unauthenticated`] for an unknown or expired token.
    pub async fn current(&self, token: &SessionToken) -> Result<UserProfile, IdentityError> {
        let digest = self.tools().secrets().digest(token.expose());
        let session = self.repository().find(digest).await?;
        let session = session.ok_or(IdentityError::Unauthenticated)?;
        self.used(session).await?;
        let user = self.repository().by_id(session.user()).await?;
        user.ok_or(IdentityError::Unauthenticated)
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
        let user = self.current(token).await?;
        let digest = self.tools().secrets().digest(token.expose());
        self.repository().end(digest).await?;
        Ok(user)
    }
}

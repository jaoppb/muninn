//! What the operator does from the command line. Neither needs registration to be open.

use super::error::{IdentityError, RegisterError};
use super::ports::{Hasher, Users};
use super::requests::{NewUser, PasswordChange};
use super::service::Identity;
use crate::domain::{Email, Password, Registered};

impl<R: Users, H: Hasher> Identity<R, H> {
    /// Creates a user and returns their generated password.
    ///
    /// # Errors
    ///
    /// When the email is taken or the store fails.
    pub async fn create_user(&self, registered: Registered) -> Result<Password, IdentityError> {
        let taken = self.repository().by_email(registered.email()).await?;
        taken
            .is_none()
            .then_some(())
            .ok_or(RegisterError::EmailTaken)?;
        let password = self.tools().secrets().password()?;
        let hash = self.passwords().hasher().hash(password.clone()).await?;
        let user_id = self.tools().new_user_id();
        let context = self.tools().context(user_id, self.tools().correlation());
        self.store(NewUser::new(registered, hash, context)).await?;
        Ok(password)
    }

    /// Gives a user a generated password and ends their sessions.
    ///
    /// # Errors
    ///
    /// When no user has the email or the store fails.
    pub async fn reset_password(&self, email: &Email) -> Result<Password, IdentityError> {
        let user = self.repository().by_email(email).await?;
        let user = user.ok_or(IdentityError::UnknownUser)?;
        let password = self.tools().secrets().password()?;
        let hash = self.passwords().hasher().hash(password.clone()).await?;
        let context = self
            .tools()
            .context(user.user_id(), self.tools().correlation());
        let change = PasswordChange::new(user, hash, context);
        self.repository().change_password(change).await?;
        Ok(password)
    }
}

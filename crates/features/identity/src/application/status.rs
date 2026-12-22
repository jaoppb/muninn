//! What a visitor may do about signing up, so the right screen is shown before they type.

use super::error::PortError;
use super::ports::{Hasher, Users};
use super::register::RegistrationMode;
use super::service::Identity;

/// Who can register right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationStatus {
    /// No user exists: the first one registers with the setup token.
    Setup,
    /// Anyone can register.
    Open,
    /// Only the operator creates users.
    Closed,
}

impl<R: Users, H: Hasher> Identity<R, H> {
    /// Who can register right now.
    ///
    /// # Errors
    ///
    /// When the users cannot be read.
    pub async fn registration_status(&self) -> Result<RegistrationStatus, PortError> {
        Ok(match (self.repository().any().await?, self.gate().mode()) {
            (false, _) => RegistrationStatus::Setup,
            (true, RegistrationMode::Open) => RegistrationStatus::Open,
            (true, RegistrationMode::Closed) => RegistrationStatus::Closed,
        })
    }
}

//! Passwords and their hashes. Neither ever prints.

use std::fmt;

use super::Email;

const SHORTEST: usize = 12;
const LONGEST: usize = 128;

/// Why a password cannot be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum WeakPassword {
    /// Under 12 characters.
    #[error("the password is shorter than 12 characters")]
    TooShort,
    /// Over 128 characters.
    #[error("the password is longer than 128 characters")]
    TooLong,
    /// The password is the email.
    #[error("the password is the email")]
    IsEmail,
}

/// A password someone proposes, not yet checked against the rules.
#[derive(Clone, PartialEq, Eq)]
pub struct Proposal(String);

impl Proposal {
    /// The text as sent.
    #[must_use]
    pub const fn new(raw: String) -> Self {
        Self(raw)
    }

    /// As a password given to sign in, see [`Password::submitted`].
    #[must_use]
    pub fn submitted(self) -> Option<Password> {
        Password::submitted(self.0)
    }
}

impl fmt::Debug for Proposal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Proposal(redacted)")
    }
}

/// A password in the clear, on its way to the hash.
#[derive(Clone, PartialEq, Eq)]
pub struct Password(String);

impl Password {
    /// A password someone is choosing: 12 to 128 characters, different from the email, with no
    /// composition rules.
    ///
    /// # Errors
    ///
    /// When it breaks one of those rules.
    pub fn chosen(proposal: Proposal, email: &Email) -> Result<Self, WeakPassword> {
        let Proposal(raw) = proposal;
        let length = raw.chars().count();
        (length >= SHORTEST)
            .then_some(())
            .ok_or(WeakPassword::TooShort)?;
        (length <= LONGEST)
            .then_some(())
            .ok_or(WeakPassword::TooLong)?;
        let is_email = raw.trim().to_lowercase() == email.as_str();
        (!is_email)
            .then_some(Self(raw))
            .ok_or(WeakPassword::IsEmail)
    }

    /// A password given to sign in. `None` if no user can have it, being too long to hash.
    #[must_use]
    pub fn submitted(raw: String) -> Option<Self> {
        (raw.chars().count() <= LONGEST).then_some(Self(raw))
    }

    /// The text, for the hash function and for showing a generated password once.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(redacted)")
    }
}

/// An argon2id hash as a PHC string, which carries its parameters.
#[derive(Clone, PartialEq, Eq)]
pub struct PasswordHash(String);

impl PasswordHash {
    /// A hash as computed or stored.
    #[must_use]
    pub const fn new(phc: String) -> Self {
        Self(phc)
    }

    /// The PHC string, for storage and verification.
    #[must_use]
    pub fn phc(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PasswordHash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PasswordHash(redacted)")
    }
}

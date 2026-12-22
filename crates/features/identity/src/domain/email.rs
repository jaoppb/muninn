//! The sign-in name. It is never verified: Muninn sends no email.

use std::fmt;

/// The longest address SMTP can carry.
const LONGEST: usize = 254;

/// Not an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not an email address")]
pub struct InvalidEmail;

/// Something on both sides of the one `@`.
fn is_address(local: &str, domain: &str) -> bool {
    !local.is_empty() && !domain.is_empty() && !domain.contains('@')
}

/// An address, trimmed and lowercased; users are unique in this form. It never prints in `Debug`,
/// because it is personal data.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

impl Email {
    /// Normalizes `raw`.
    ///
    /// # Errors
    ///
    /// Unless it has one `@` with something on both sides, no space, and at most 254 bytes.
    pub fn parse(raw: &str) -> Result<Self, InvalidEmail> {
        let email = raw.trim().to_lowercase();
        let shaped = email
            .split_once('@')
            .is_some_and(|(local, domain)| is_address(local, domain));
        let clean = !email
            .chars()
            .any(|letter| letter.is_whitespace() || letter.is_control());
        (shaped && clean && email.len() <= LONGEST)
            .then_some(Self(email))
            .ok_or(InvalidEmail)
    }

    /// The normalized address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Email {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Email(redacted)")
    }
}

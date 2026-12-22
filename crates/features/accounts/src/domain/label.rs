//! The free texts of a bank account: its name and its institution.

use std::fmt;

/// The most characters either has.
const LONGEST: usize = 100;

/// Empty, longer than 100 characters, or holding a control character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a name of 1 to 100 characters")]
pub struct InvalidLabel;

fn tidy(raw: &str) -> Result<String, InvalidLabel> {
    let trimmed = raw.trim();
    let controlled = trimmed.chars().any(char::is_control);
    let length = trimmed.chars().count();
    (!controlled && (1..=LONGEST).contains(&length))
        .then(|| trimmed.to_owned())
        .ok_or(InvalidLabel)
}

/// What the person calls an account. Trimmed, and not unique. It never prints in `Debug`,
/// because it is personal data.
#[derive(Clone, PartialEq, Eq)]
pub struct AccountName(String);

impl AccountName {
    /// Trims `raw`.
    ///
    /// # Errors
    ///
    /// Unless 1 to 100 characters are left and none is a control character.
    pub fn parse(raw: &str) -> Result<Self, InvalidLabel> {
        tidy(raw).map(Self)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AccountName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AccountName(redacted)")
    }
}

/// The bank or wallet an account is held at. Trimmed, and never printed in `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct Institution(String);

impl Institution {
    /// Trims `raw`.
    ///
    /// # Errors
    ///
    /// As [`AccountName::parse`].
    pub fn parse(raw: &str) -> Result<Self, InvalidLabel> {
        tidy(raw).map(Self)
    }

    /// The institution.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Institution {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Institution(redacted)")
    }
}

//! The name of a bank. It is unique per person ignoring case, accents and extra spaces.

use std::fmt;

use muninn_core::text::folded;
use unicode_normalization::UnicodeNormalization as _;

/// The most characters a name has.
const LONGEST: usize = 50;

/// Empty, longer than 50 characters, or holding a control character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a name")]
pub struct InvalidName;

/// A name as shown: trimmed, with single spaces, composed (NFC). It never prints in `Debug`,
/// because it is personal data.
#[derive(Clone, PartialEq, Eq)]
pub struct BankName(String);

impl BankName {
    /// Tidies `raw`.
    ///
    /// # Errors
    ///
    /// Unless 1 to 50 characters are left and none is a control character.
    pub fn parse(raw: &str) -> Result<Self, InvalidName> {
        let trimmed = raw.trim();
        let controlled = trimmed.chars().any(char::is_control);
        let spaced = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");
        let name: String = spaced.nfc().collect();
        let length = name.chars().count();
        (!controlled && (1..=LONGEST).contains(&length))
            .then_some(Self(name))
            .ok_or(InvalidName)
    }

    /// Tidies `raw` and keeps as much of it as a name holds.
    ///
    /// # Errors
    ///
    /// When nothing is left or a control character is.
    pub fn truncated(raw: &str) -> Result<Self, InvalidName> {
        let spaced = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let cut: String = spaced.nfc().take(LONGEST).collect();
        Self::parse(&cut)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// What two names that count as the same share, and what orders a list.
    #[must_use]
    pub fn key(&self) -> NameKey {
        NameKey(folded(&self.0))
    }
}

impl fmt::Debug for BankName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("BankName(redacted)")
    }
}

/// A name without its case and accents, only for comparing.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct NameKey(String);

impl NameKey {
    /// The folded text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for NameKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("NameKey(redacted)")
    }
}

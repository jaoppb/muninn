//! The free texts of a credit card: its name and its issuer.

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

/// What the person calls a card. Trimmed, and not unique. It never prints in `Debug`,
/// because it is personal data.
#[derive(Clone, PartialEq, Eq)]
pub struct CardName(String);

impl CardName {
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

impl fmt::Debug for CardName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CardName(redacted)")
    }
}

/// The bank or company that issues a card. Trimmed, and never printed in `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct Issuer(String);

impl Issuer {
    /// Trims `raw`.
    ///
    /// # Errors
    ///
    /// As [`CardName::parse`].
    pub fn parse(raw: &str) -> Result<Self, InvalidLabel> {
        tidy(raw).map(Self)
    }

    /// The issuer.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Issuer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Issuer(redacted)")
    }
}

/// What a card is called and who issues it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardLabels {
    name: CardName,
    issuer: Issuer,
}

impl CardLabels {
    /// A card called `name`, issued by `issuer`.
    #[must_use]
    pub const fn new(name: CardName, issuer: Issuer) -> Self {
        Self { name, issuer }
    }

    /// What the person calls the card.
    #[must_use]
    pub const fn name(&self) -> &CardName {
        &self.name
    }

    /// Who issues it.
    #[must_use]
    pub const fn issuer(&self) -> &Issuer {
        &self.issuer
    }
}

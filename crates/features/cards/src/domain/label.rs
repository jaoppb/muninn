//! What a credit card is called.

use std::fmt;

use super::CardBank;

/// The most characters a name has.
const LONGEST: usize = 100;
/// The fewest digits in a row that may be a card number.
const CARD_NUMBER: usize = 13;

/// Empty, longer than 100 characters, holding a control character or a card number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a name of 1 to 100 characters")]
pub struct InvalidLabel;

/// Whether `text` has 13 digits or more in a row, counting over spaces and hyphens.
fn numbered(text: &str) -> bool {
    let joined = text.chars().filter(|found| !matches!(found, ' ' | '-'));
    let joined: String = joined.collect();
    let mut runs = joined.split(|found: char| !found.is_ascii_digit());
    runs.any(|run| run.len() >= CARD_NUMBER)
}

fn tidy(raw: &str) -> Result<String, InvalidLabel> {
    let trimmed = raw.trim();
    let controlled = trimmed.chars().any(char::is_control);
    let length = trimmed.chars().count();
    (!controlled && !numbered(trimmed) && (1..=LONGEST).contains(&length))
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
    /// Unless 1 to 100 characters are left, none is a control character and no 13 digits or
    /// more follow each other, spaces and hyphens ignored.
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

/// What a card is called and where it is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardLabels {
    name: CardName,
    bank: CardBank,
}

impl CardLabels {
    /// A card called `name`, of `bank`.
    #[must_use]
    pub const fn new(name: CardName, bank: CardBank) -> Self {
        Self { name, bank }
    }

    /// What the person calls the card.
    #[must_use]
    pub const fn name(&self) -> &CardName {
        &self.name
    }

    /// Its bank, product and last digits.
    #[must_use]
    pub const fn bank(&self) -> &CardBank {
        &self.bank
    }
}

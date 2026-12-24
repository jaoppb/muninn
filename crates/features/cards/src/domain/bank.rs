//! The bank a card is at, its product there and the last 4 digits of its number.

use muninn_core::calendar::Instant;
use std::fmt;

use muninn_core::typed_id;

typed_id! {
    /// The id of a bank, which the `banks` slice owns.
    BankId
}

/// The most characters a product key has.
const LONGEST_KEY: usize = 50;

/// Not a key of 1 to 50 lower case letters, digits and hyphens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a product key")]
pub struct InvalidProductKey;

/// Not 4 digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not 4 digits")]
pub struct InvalidLastFour;

/// The stable key of a card product, unique within its bank. It never prints in `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct ProductKey(String);

impl ProductKey {
    /// `raw` as a key. Whether a bank offers it is not asked here.
    ///
    /// # Errors
    ///
    /// Unless it is 1 to 50 lower case ASCII letters, digits and hyphens.
    pub fn parse(raw: &str) -> Result<Self, InvalidProductKey> {
        let allowed = |found: char| matches!(found, 'a'..='z' | '0'..='9' | '-');
        let fits = (1..=LONGEST_KEY).contains(&raw.len()) && raw.chars().all(allowed);
        fits.then(|| Self(raw.to_owned())).ok_or(InvalidProductKey)
    }

    /// The key.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ProductKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ProductKey(redacted)")
    }
}

/// The last 4 digits of a card's number, all of it that is ever kept. It never prints in
/// `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct LastFour(String);

impl LastFour {
    /// `raw` as the digits.
    ///
    /// # Errors
    ///
    /// Unless it is exactly 4 ASCII digits.
    pub fn parse(raw: &str) -> Result<Self, InvalidLastFour> {
        let four = raw.len() == 4 && raw.chars().all(|found| found.is_ascii_digit());
        four.then(|| Self(raw.to_owned())).ok_or(InvalidLastFour)
    }

    /// The digits.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for LastFour {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("LastFour(redacted)")
    }
}

/// Where a card is from: its bank and, when the person says, its product and last digits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardBank {
    bank_id: BankId,
    product: Option<ProductKey>,
    last_four: Option<LastFour>,
}

impl CardBank {
    /// A card of the bank `bank_id`, with no product or digits.
    #[must_use]
    pub const fn new(bank_id: BankId) -> Self {
        Self {
            bank_id,
            product: None,
            last_four: None,
        }
    }

    /// The same card as `product`, or as none.
    #[must_use]
    pub fn as_product(self, product: Option<ProductKey>) -> Self {
        Self { product, ..self }
    }

    /// The same card with a number ending in `last_four`, or unsaid.
    #[must_use]
    pub fn ending(self, last_four: Option<LastFour>) -> Self {
        Self { last_four, ..self }
    }

    /// The bank.
    #[must_use]
    pub const fn bank_id(&self) -> BankId {
        self.bank_id
    }

    /// The product.
    #[must_use]
    pub const fn product(&self) -> Option<&ProductKey> {
        self.product.as_ref()
    }

    /// The last 4 digits.
    #[must_use]
    pub const fn last_four(&self) -> Option<&LastFour> {
        self.last_four.as_ref()
    }
}

/// Whether a bank takes new cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankState {
    /// It does.
    Active,
    /// Only the cards that have it keep it, as they have since this instant.
    Archived(Instant),
}

/// A name of a bank or of a product, as its owner recorded it. It never prints in `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct BankTitle(String);

impl BankTitle {
    /// `text`, which its owner has validated.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for BankTitle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("BankTitle(redacted)")
    }
}

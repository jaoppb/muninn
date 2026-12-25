//! A currency named by its ISO 4217 code.

use std::fmt;
use std::str::FromStr;

use super::codes::{CODES, UNOFFERED};

/// The text is not an ISO 4217 code this crate knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not an ISO 4217 currency code")]
pub struct UnknownCurrency;

/// An ISO 4217 currency. The default is BRL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Currency(&'static str);

impl Currency {
    /// The Brazilian real.
    pub const BRL: Self = Self("BRL");

    /// The three-letter code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        self.0
    }

    /// The currencies to choose from, by code. Every other known one is still accepted.
    pub fn offered() -> impl Iterator<Item = Self> {
        let offered = CODES.iter().filter(|code| !UNOFFERED.contains(code));
        offered.map(|code| Self(code))
    }
}

impl Default for Currency {
    fn default() -> Self {
        Self::BRL
    }
}

impl FromStr for Currency {
    type Err = UnknownCurrency;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        CODES
            .binary_search(&code)
            .ok()
            .and_then(|position| CODES.get(position))
            .map(|known| Self(known))
            .ok_or(UnknownCurrency)
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

//! Money on the wire: `{minorUnits, currency}` (ADR 0003 and 0011).

use muninn_core::money::{Currency, Money, UnknownCurrency};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// An exact amount.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MoneyAmount {
    /// Centavos, or the minor unit of the currency. May be negative.
    #[serde(rename = "minorUnits")]
    minor_units: i64,
    /// An ISO 4217 code.
    currency: String,
}

impl From<Money> for MoneyAmount {
    fn from(money: Money) -> Self {
        Self {
            minor_units: money.minor_units(),
            currency: money.currency().code().to_owned(),
        }
    }
}

impl TryFrom<&MoneyAmount> for Money {
    type Error = UnknownCurrency;

    fn try_from(amount: &MoneyAmount) -> Result<Self, UnknownCurrency> {
        Ok(Self::new(amount.minor_units, amount.currency.parse()?))
    }
}

/// An amount whose currency may be left out, which means BRL.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MoneyInput {
    /// Centavos, or the minor unit of the currency. May be negative.
    #[serde(rename = "minorUnits")]
    minor_units: i64,
    /// An ISO 4217 code; `BRL` when absent.
    currency: Option<String>,
}

impl TryFrom<&MoneyInput> for Money {
    type Error = UnknownCurrency;

    fn try_from(amount: &MoneyInput) -> Result<Self, UnknownCurrency> {
        let currency = amount.currency.as_deref().map(str::parse);
        let currency: Currency = currency.transpose()?.unwrap_or_default();
        Ok(Self::new(amount.minor_units, currency))
    }
}

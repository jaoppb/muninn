//! The money value object.

use std::iter;
use std::num::NonZeroU16;

use super::Currency;

/// Why an operation on money was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MoneyError {
    /// Amounts of different currencies are never combined.
    #[error("cannot combine {left} with {right}")]
    CurrencyMismatch {
        /// The currency of the left side.
        left: Currency,
        /// The currency of the right side.
        right: Currency,
    },
    /// The result does not fit in a signed 64-bit count of minor units.
    #[error("the amount is out of range")]
    Overflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MinorUnits(i64);

/// A signed count of minor units (centavos) of one currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Money {
    amount: MinorUnits,
    currency: Currency,
}

impl Money {
    /// `minor_units` of `currency`.
    #[must_use]
    pub const fn new(minor_units: i64, currency: Currency) -> Self {
        Self {
            amount: MinorUnits(minor_units),
            currency,
        }
    }

    /// The count of minor units.
    #[must_use]
    pub const fn minor_units(self) -> i64 {
        self.amount.0
    }

    /// The currency.
    #[must_use]
    pub const fn currency(self) -> Currency {
        self.currency
    }

    /// The sum of both amounts.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when the currencies differ or the sum is out of range.
    pub fn checked_add(self, other: Self) -> Result<Self, MoneyError> {
        self.combine(other, i64::checked_add)
    }

    /// This amount less `other`.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when the currencies differ or the difference is out of range.
    pub fn checked_sub(self, other: Self) -> Result<Self, MoneyError> {
        self.combine(other, i64::checked_sub)
    }

    /// The amount with its sign flipped.
    ///
    /// # Errors
    ///
    /// [`MoneyError::Overflow`] for the smallest representable amount.
    pub fn checked_neg(self) -> Result<Self, MoneyError> {
        let negated = self.amount.0.checked_neg().ok_or(MoneyError::Overflow)?;
        Ok(Self::new(negated, self.currency))
    }

    /// Splits into `parts` amounts that sum to the whole. Every part is the quotient rounded
    /// toward zero, and the first also takes the whole remainder. Parts may be zero.
    #[must_use]
    pub fn split(self, parts: NonZeroU16) -> Vec<Self> {
        // The divisor is positive, so neither the division nor the addition can fail.
        let divisor = i64::from(parts.get());
        let share = self.amount.0.checked_div(divisor).unwrap_or_default();
        let remainder = self.amount.0.checked_rem(divisor).unwrap_or_default();
        let first = share.saturating_add(remainder);
        let rest = usize::from(parts.get()).saturating_sub(1);
        iter::once(Self::new(first, self.currency))
            .chain(iter::repeat_n(Self::new(share, self.currency), rest))
            .collect()
    }

    fn combine(
        self,
        other: Self,
        operation: fn(i64, i64) -> Option<i64>,
    ) -> Result<Self, MoneyError> {
        self.same_currency(other)?;
        let result = operation(self.amount.0, other.amount.0).ok_or(MoneyError::Overflow)?;
        Ok(Self::new(result, self.currency))
    }

    fn same_currency(self, other: Self) -> Result<(), MoneyError> {
        let mismatch = MoneyError::CurrencyMismatch {
            left: self.currency,
            right: other.currency,
        };
        (self.currency == other.currency)
            .then_some(())
            .ok_or(mismatch)
    }
}

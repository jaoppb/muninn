//! How a refund comes off the installments of a purchase that are still to be billed.

use std::num::NonZeroU16;

use super::{Money, MoneyError};

/// What a refund does to the installments that are not on closed statements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InstallmentRefund {
    /// Nothing: the whole refund is one credit and the installments keep being billed.
    #[default]
    Credit,
    /// The last installments are removed or reduced first.
    CancelLast,
    /// The next installments are removed or reduced first.
    CancelNext,
    /// Every installment drops by the same amount, the remainder on the first.
    Spread,
}

/// Takes up to `wanted` off `part` and answers what is still wanted.
fn drained(part: &mut Money, wanted: Money) -> Result<Money, MoneyError> {
    let most = part.minor_units().min(wanted.minor_units());
    let taken = Money::new(most, part.currency());
    *part = part.checked_sub(taken)?;
    wanted.checked_sub(taken)
}

fn in_order<'part>(
    parts: impl Iterator<Item = &'part mut Money>,
    amount: Money,
) -> Result<Money, MoneyError> {
    let mut parts = parts;
    parts.try_fold(amount, |left, part| drained(part, left))
}

fn holding(part: &Money) -> bool {
    part.minor_units() > 0
}

/// How many parts still have something, `None` when none does.
fn held(parts: &[Money]) -> Option<NonZeroU16> {
    let count = parts.iter().filter(|part| holding(part)).count();
    u16::try_from(count).ok().and_then(NonZeroU16::new)
}

/// One round of an even split over the parts that still have something.
fn round(parts: &mut [Money], count: NonZeroU16, amount: Money) -> Result<Money, MoneyError> {
    let shares = amount.split(count);
    let mut left = Money::new(0, amount.currency());
    let taking = parts.iter_mut().filter(|part| holding(part)).zip(shares);
    for (part, share) in taking {
        left = left.checked_add(drained(part, share)?)?;
    }
    Ok(left)
}

fn spread(parts: &mut [Money], amount: Money) -> Result<Money, MoneyError> {
    let mut left = amount;
    while left.minor_units() > 0 {
        let Some(count) = held(parts) else {
            break;
        };
        left = round(parts, count, left)?;
    }
    Ok(left)
}

impl InstallmentRefund {
    /// The stored and served word.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Credit => "credit",
            Self::CancelLast => "cancel_last",
            Self::CancelNext => "cancel_next",
            Self::Spread => "spread",
        }
    }

    /// The rule named by `code`.
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        let every = [
            Self::Credit,
            Self::CancelLast,
            Self::CancelNext,
            Self::Spread,
        ];
        every.into_iter().find(|rule| rule.code() == code)
    }

    /// Takes `amount` off the `open` installments, in order of billing, and answers what stays a
    /// credit: all of it under [`InstallmentRefund::Credit`], otherwise what exceeds them.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a currency differs.
    pub fn take(self, open: &mut [Money], amount: Money) -> Result<Money, MoneyError> {
        match self {
            Self::Credit => Ok(amount),
            Self::CancelLast => in_order(open.iter_mut().rev(), amount),
            Self::CancelNext => in_order(open.iter_mut(), amount),
            Self::Spread => spread(open, amount),
        }
    }
}

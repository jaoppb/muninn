//! Money with the tags it counts in, and how it is divided.

use muninn_core::money::{Currency, Money, MoneyError};

use super::TagId;

/// An amount above zero and the tags it counts in, none for untagged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Share {
    tags: Tagging,
    amount: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Tagging(Vec<TagId>);

impl Share {
    /// `amount` counting in each of `tags`.
    #[must_use]
    pub const fn new(tags: Vec<TagId>, amount: Money) -> Self {
        Self {
            tags: Tagging(tags),
            amount,
        }
    }

    /// The tags.
    #[must_use]
    pub fn tags(&self) -> &[TagId] {
        &self.tags.0
    }

    /// How much.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}

/// The sum of the shares, in `currency`.
///
/// # Errors
///
/// [`MoneyError`] when a currency differs or the sum is out of range.
pub fn total<'share>(
    currency: Currency,
    shares: impl IntoIterator<Item = &'share Share>,
) -> Result<Money, MoneyError> {
    let zero = Money::new(0, currency);
    let mut amounts = shares.into_iter().map(Share::amount);
    amounts.try_fold(zero, Money::checked_add)
}

/// The part of `amount` that the first `reached` of `sum` take, rounded down.
fn upto(amount: Money, reached: Money, sum: Money) -> Result<Money, MoneyError> {
    let product = i128::from(amount.minor_units()).checked_mul(i128::from(reached.minor_units()));
    let found = product.and_then(|product| product.checked_div(i128::from(sum.minor_units())));
    let found = found.and_then(|found| i64::try_from(found).ok());
    let minor_units = found.ok_or(MoneyError::Overflow)?;
    Ok(Money::new(minor_units, amount.currency()))
}

/// `amount` as it is handed out: the units reached so far and what they were given.
struct Dividing {
    amount: Money,
    sum: Money,
    reached: Money,
    given: Money,
}

impl Dividing {
    /// The part of the next unit, none when it rounds to nothing.
    fn take(&mut self, unit: &Share) -> Result<Option<Share>, MoneyError> {
        self.reached = self.reached.checked_add(unit.amount())?;
        let now = upto(self.amount, self.reached, self.sum)?;
        let part = now.checked_sub(self.given)?;
        self.given = now;
        let some = part.minor_units() > 0;
        Ok(some.then(|| Share::new(unit.tags().to_vec(), part)))
    }
}

/// `amount` divided over `units` in proportion to their amounts, to the cent: each gets what
/// the ones up to it take, less what the ones before it took. With nothing to divide over it
/// stays untagged.
///
/// # Errors
///
/// [`MoneyError`] when a sum is out of range.
pub fn divided(amount: Money, units: &[Share]) -> Result<Vec<Share>, MoneyError> {
    let sum = total(amount.currency(), units)?;
    if sum.minor_units() <= 0 {
        return Ok(vec![Share::new(Vec::new(), amount)]);
    }
    let mut dividing = Dividing {
        amount,
        sum,
        reached: Money::new(0, amount.currency()),
        given: Money::new(0, amount.currency()),
    };
    let shares = units.iter().map(|unit| dividing.take(unit));
    let shares: Vec<Option<Share>> = shares.collect::<Result<_, _>>()?;
    Ok(shares.into_iter().flatten().collect())
}

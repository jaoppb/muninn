//! Income and expenses of one currency.

use muninn_core::money::{Currency, Money, MoneyError};

/// What came in and what went out, in one currency. Both are zero or above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    income: Money,
    expenses: Money,
}

impl Totals {
    /// `income` and `expenses`.
    #[must_use]
    pub const fn new(income: Money, expenses: Money) -> Self {
        Self { income, expenses }
    }

    /// Nothing of `currency`.
    #[must_use]
    pub const fn zero(currency: Currency) -> Self {
        Self::new(Money::new(0, currency), Money::new(0, currency))
    }

    /// What came in.
    #[must_use]
    pub const fn income(&self) -> Money {
        self.income
    }

    /// What went out.
    #[must_use]
    pub const fn expenses(&self) -> Money {
        self.expenses
    }

    /// The currency of both.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.income.currency()
    }

    /// Income less expenses.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when it is out of range.
    pub fn net(&self) -> Result<Money, MoneyError> {
        self.income.checked_sub(self.expenses)
    }

    /// Both sums.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when the currencies differ or a sum is out of range.
    pub fn plus(&self, other: Self) -> Result<Self, MoneyError> {
        let income = self.income.checked_add(other.income)?;
        let expenses = self.expenses.checked_add(other.expenses)?;
        Ok(Self::new(income, expenses))
    }

    /// [`Totals::plus`] by value, for folding.
    ///
    /// # Errors
    ///
    /// As [`Totals::plus`].
    pub fn sum(self, other: Self) -> Result<Self, MoneyError> {
        self.plus(other)
    }

    /// These with one movement more: above zero is income, below it an expense.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when the currencies differ or a sum is out of range.
    pub fn moved(&self, signed: Money) -> Result<Self, MoneyError> {
        self.plus(movement(signed)?)
    }
}

fn movement(signed: Money) -> Result<Totals, MoneyError> {
    let none = Money::new(0, signed.currency());
    if signed.minor_units() > 0 {
        return Ok(Totals::new(signed, none));
    }
    Ok(Totals::new(none, signed.checked_neg()?))
}

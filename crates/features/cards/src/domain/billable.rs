//! What a purchase bills once its refunds are taken off.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{InstallmentCount, InstallmentPlan, Money, MoneyError};

use super::{Credited, CycleHistory, Installment, Refunding};

/// The installments a purchase still bills and what its refunds credit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Billed {
    installments: Installments,
    credits: Credits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Installments(Vec<Installment>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Credits(Vec<Credited>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Refundings(Vec<Refunding>);

impl Billed {
    /// The installments above zero, in order.
    #[must_use]
    pub fn installments(&self) -> &[Installment] {
        &self.installments.0
    }

    /// One entry per refund, in the order they were posted.
    #[must_use]
    pub fn credits(&self) -> &[Credited] {
        &self.credits.0
    }
}

/// What is billed for a purchase, before the statements are known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Billable {
    date: CalendarDate,
    amount: Money,
    plan: InstallmentPlan,
    refunds: Refundings,
}

/// The installments of a purchase as refunds are taken off them.
struct Parts<'history> {
    history: &'history CycleHistory,
    closings: Closings,
    amounts: Amounts,
}

struct Closings(Vec<CalendarDate>);

struct Amounts(Vec<Money>);

impl Parts<'_> {
    /// Takes a refund off the installments from its statement on.
    fn take(&mut self, refunding: Refunding) -> Result<Option<Credited>, MoneyError> {
        let found = self.history.closing_after(refunding.posted());
        found
            .map(|closing| self.credited(refunding, closing))
            .transpose()
    }

    fn credited(
        &mut self,
        refunding: Refunding,
        closing: CalendarDate,
    ) -> Result<Credited, MoneyError> {
        let first = self.closings.0.iter().position(|found| *found >= closing);
        let open = first.and_then(|first| self.amounts.0.get_mut(first..));
        let (amount, rule) = (refunding.amount(), refunding.rule());
        let credit = match open {
            Some(open) => rule.take(open, amount)?,
            None => amount,
        };
        Ok(Credited::new(refunding, closing, credit))
    }

    fn installments(self) -> Vec<Installment> {
        let numbers = (1..).filter_map(InstallmentCount::new);
        let every = numbers.zip(self.amounts.0).zip(self.closings.0);
        let billed = every.filter(|((_, amount), _)| amount.minor_units() > 0);
        billed
            .map(|((number, amount), closing)| Installment::new(closing, number, amount))
            .collect()
    }
}

impl Billable {
    /// `amount` bought on `date`, billed at once and not refunded.
    #[must_use]
    pub fn new(date: CalendarDate, amount: Money) -> Self {
        Self {
            date,
            amount,
            plan: InstallmentPlan::default(),
            refunds: Refundings(Vec::new()),
        }
    }

    /// The same billed in `plan`.
    #[must_use]
    pub const fn in_installments(mut self, plan: InstallmentPlan) -> Self {
        self.plan = plan;
        self
    }

    /// The same refunded by `refunds`.
    #[must_use]
    pub fn refunded(mut self, refunds: Vec<Refunding>) -> Self {
        self.refunds = Refundings(refunds);
        self
    }

    /// The day of the purchase.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// What is billed for it before refunds.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }

    /// Its installments.
    #[must_use]
    pub const fn plan(&self) -> InstallmentPlan {
        self.plan
    }

    /// What its refunds add up to, in its currency.
    #[must_use]
    pub fn sum_refunded(&self) -> Money {
        let amounts = self
            .refunds
            .0
            .iter()
            .map(|found| found.amount().minor_units());
        let sum = amounts.fold(0_i64, i64::saturating_add);
        Money::new(sum, self.amount.currency())
    }

    /// What is billed for it less its refunds.
    #[must_use]
    pub fn refundable(&self) -> Money {
        let left = self.amount.minor_units();
        let left = left.saturating_sub(self.sum_refunded().minor_units());
        Money::new(left, self.amount.currency())
    }

    /// Its installments, each on the statement after the one before, the first on the statement
    /// of its date, less what refunds took off the ones not closed when each was posted.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a refund has another currency.
    pub fn billed(&self, history: &CycleHistory) -> Result<Billed, MoneyError> {
        let amounts = self.plan.parts(self.amount);
        let closings = history.closings_after(self.date).take(amounts.len());
        let mut parts = Parts {
            history,
            closings: Closings(closings.collect()),
            amounts: Amounts(amounts),
        };
        let mut refunds = self.refunds.0.clone();
        refunds.sort_by_key(|found| (found.posted(), found.refund()));
        let credits = refunds.into_iter().map(|found| parts.take(found));
        let credits: Vec<_> = credits.collect::<Result<_, _>>()?;
        Ok(Billed {
            installments: Installments(parts.installments()),
            credits: Credits(credits.into_iter().flatten().collect()),
        })
    }
}

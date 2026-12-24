//! What a purchase bills once its refunds are taken off, and the credit left over that goes from
//! one statement to the next.

use std::collections::BTreeMap;

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{InstallmentCount, InstallmentPlan, InstallmentRefund, Money, MoneyError};
use muninn_core::typed_id;

use super::{CycleHistory, Installment};

typed_id! {
    /// The id of a refund, which the `entries` slice records.
    RefundRef
}

/// How much of a refund and what it does to the installments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Taking {
    amount: Money,
    rule: InstallmentRefund,
}

/// A refund of a purchase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refunding {
    refund: RefundRef,
    date: CalendarDate,
    posted: CalendarDate,
    taking: Taking,
}

impl Refunding {
    /// The refund `refund` of `amount` on `date`, on the statement of that day, crediting all of
    /// it until [`Refunding::by`].
    #[must_use]
    pub const fn new(refund: RefundRef, date: CalendarDate, amount: Money) -> Self {
        let taking = Taking {
            amount,
            rule: InstallmentRefund::Credit,
        };
        Self {
            refund,
            date,
            posted: date,
            taking,
        }
    }

    /// The same, placed on the statement of `posted`.
    #[must_use]
    pub const fn posted_on(mut self, posted: CalendarDate) -> Self {
        self.posted = posted;
        self
    }

    /// The same, taken off the installments by `rule`.
    #[must_use]
    pub const fn by(mut self, rule: InstallmentRefund) -> Self {
        self.taking.rule = rule;
        self
    }

    /// Its id.
    #[must_use]
    pub const fn refund(&self) -> RefundRef {
        self.refund
    }

    /// The day the person says it happened.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// The day that places it on a statement.
    #[must_use]
    pub const fn posted(&self) -> CalendarDate {
        self.posted
    }

    /// What it does to the installments.
    #[must_use]
    pub const fn rule(&self) -> InstallmentRefund {
        self.taking.rule
    }

    /// Its whole amount.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.taking.amount
    }
}

/// What a refund put on a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Credited {
    refunding: Refunding,
    closing: CalendarDate,
    credit: Money,
}

impl Credited {
    /// The refund.
    #[must_use]
    pub const fn refunding(&self) -> Refunding {
        self.refunding
    }

    /// The closing date of the statement it is on.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }

    /// What it takes off that statement's total: what did not come off installments.
    #[must_use]
    pub const fn credit(&self) -> Money {
        self.credit
    }
}

/// The installments a purchase still bills and what its refunds credit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Billed {
    installments: Vec<Installment>,
    credits: Vec<Credited>,
}

impl Billed {
    /// The installments above zero, in order.
    #[must_use]
    pub fn installments(&self) -> &[Installment] {
        &self.installments
    }

    /// One entry per refund, in the order they were posted.
    #[must_use]
    pub fn credits(&self) -> &[Credited] {
        &self.credits
    }
}

/// What is billed for a purchase, before the statements are known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Billable {
    date: CalendarDate,
    amount: Money,
    plan: InstallmentPlan,
    refunds: Vec<Refunding>,
}

/// The installments of a purchase as refunds are taken off them.
struct Parts<'history> {
    history: &'history CycleHistory,
    closings: Vec<CalendarDate>,
    amounts: Vec<Money>,
}

impl Parts<'_> {
    /// Takes a refund off the installments from its statement on.
    fn take(&mut self, refunding: Refunding) -> Result<Option<Credited>, MoneyError> {
        let Some(closing) = self.history.closing_after(refunding.posted) else {
            return Ok(None);
        };
        let first = self.closings.iter().position(|found| *found >= closing);
        let open = first.and_then(|first| self.amounts.get_mut(first..));
        let Taking { amount, rule } = refunding.taking;
        let credit = match open {
            Some(open) => rule.take(open, amount)?,
            None => amount,
        };
        Ok(Some(Credited {
            refunding,
            closing,
            credit,
        }))
    }

    fn installments(self) -> Vec<Installment> {
        let numbers = (1..).filter_map(InstallmentCount::new);
        let every = numbers.zip(self.amounts).zip(self.closings);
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
            refunds: Vec::new(),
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
        self.refunds = refunds;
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
            closings: closings.collect(),
            amounts,
        };
        let mut refunds = self.refunds.clone();
        refunds.sort_by_key(|found| (found.posted, found.refund));
        let credits = refunds.into_iter().map(|found| parts.take(found));
        let credits: Vec<_> = credits.collect::<Result<_, _>>()?;
        Ok(Billed {
            installments: parts.installments(),
            credits: credits.into_iter().flatten().collect(),
        })
    }
}

/// Where the credit of statements starts and until when statements have closed.
#[derive(Debug, Clone, Copy)]
pub struct CreditSpan<'history> {
    history: &'history CycleHistory,
    first: Option<CalendarDate>,
    today: CalendarDate,
}

impl<'history> CreditSpan<'history> {
    /// The statements from the one closing on `first`, the earliest with a refund, as of
    /// `today`.
    #[must_use]
    pub const fn new(
        history: &'history CycleHistory,
        first: Option<CalendarDate>,
        today: CalendarDate,
    ) -> Self {
        Self {
            history,
            first,
            today,
        }
    }

    /// The credit each statement receives from the one before: what a closed statement's total
    /// is below zero, `net` being what a statement adds up to without it. Nothing is stored.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a sum is out of range.
    pub fn carried(
        self,
        net: impl Fn(CalendarDate) -> Result<Money, MoneyError>,
    ) -> Result<BTreeMap<CalendarDate, Money>, MoneyError> {
        let mut received = BTreeMap::new();
        let mut closing = self.first.filter(|first| *first <= self.today);
        while let Some(current) = closing {
            let mut total = net(current)?;
            if let Some(credit) = received.get(&current) {
                total = total.checked_sub(*credit)?;
            }
            closing = self.history.closing_after(current);
            if let Some(next) = closing.filter(|_| total.minor_units() < 0) {
                received.insert(next, total.checked_neg()?);
            }
            closing = closing.filter(|next| *next <= self.today);
        }
        Ok(received)
    }
}

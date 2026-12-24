//! The lines a purchase and its refunds put on statements.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Money, MoneyError};

use crate::domain::{Billed, Credited, CycleHistory, Installment, Purchase};

/// The installment of a purchase that is on one statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementPurchase {
    purchase: Purchase,
    installment: Installment,
}

impl StatementPurchase {
    /// The purchase.
    #[must_use]
    pub const fn purchase(&self) -> &Purchase {
        &self.purchase
    }

    /// Which of its installments, and what it adds to the statement.
    #[must_use]
    pub const fn installment(&self) -> Installment {
        self.installment
    }
}

/// A refund on one statement, and the purchase it is of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementRefund {
    purchase: Purchase,
    credited: Credited,
}

impl StatementRefund {
    /// The purchase refunded.
    #[must_use]
    pub const fn purchase(&self) -> &Purchase {
        &self.purchase
    }

    /// The refund and what it takes off the statement.
    #[must_use]
    pub const fn credited(&self) -> Credited {
        self.credited
    }
}

/// A purchase and what it bills on the statements of its card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Lined {
    purchase: Purchase,
    billed: Billed,
}

impl Lined {
    pub(super) fn new(purchase: Purchase, history: &CycleHistory) -> Result<Self, MoneyError> {
        let billed = purchase.billed(history)?;
        Ok(Self { purchase, billed })
    }

    pub(super) const fn billed(&self) -> &Billed {
        &self.billed
    }

    /// The installment on the statement closing on `closing`, if it has one there.
    pub(super) fn installment_on(&self, closing: CalendarDate) -> Option<StatementPurchase> {
        let mut installments = self.billed.installments().iter();
        let installment = installments.find(|found| found.closing() == closing)?;
        Some(StatementPurchase {
            purchase: self.purchase.clone(),
            installment: *installment,
        })
    }

    /// The refunds on the statement closing on `closing`.
    pub(super) fn refunds_on(
        &self,
        closing: CalendarDate,
    ) -> impl Iterator<Item = StatementRefund> {
        let credits = self.billed.credits().iter();
        let here = credits.filter(move |found| found.closing() == closing);
        here.map(|credited| StatementRefund {
            purchase: self.purchase.clone(),
            credited: *credited,
        })
    }

    /// What it adds to the statement closing on `closing`: its installment less its credits.
    pub(super) fn net(&self, closing: CalendarDate, zero: Money) -> Result<Money, MoneyError> {
        let installments = self.billed.installments().iter();
        let installments = installments.filter(|found| found.closing() == closing);
        let mut amounts = installments.map(Installment::amount);
        let billed = amounts.try_fold(zero, Money::checked_add)?;
        let credits = self.billed.credits().iter();
        let mut credits = credits.filter(|found| found.closing() == closing);
        credits.try_fold(billed, |left, found| left.checked_sub(found.credit()))
    }
}

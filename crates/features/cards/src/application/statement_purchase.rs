//! The line a purchase puts on one statement.

use muninn_core::calendar::CalendarDate;

use crate::domain::{CycleHistory, Installment, Purchase};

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

/// The installment of `purchase` on the statement closing on `closing`, if it has one there.
pub(super) fn on_statement(
    purchase: &Purchase,
    history: &CycleHistory,
    closing: CalendarDate,
) -> Option<StatementPurchase> {
    let mut installments = purchase.installments(history);
    let installment = installments.find(|found| found.closing() == closing)?;
    let purchase = purchase.clone();
    Some(StatementPurchase {
        purchase,
        installment,
    })
}

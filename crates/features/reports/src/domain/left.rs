//! What left the bank accounts in a month.

use muninn_core::money::{Money, MoneyError};

use super::detail::{Scope, methods};
use super::groups::{CardAmounts, MethodAmounts, by_card, by_tag};
use super::payments::Settled;
use super::{CardAmount, Charge, MethodAmount, Share, Tagged, total};

/// What left the bank accounts in the month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    total: Money,
    paid_by: LeftBy,
    by_tag: Tagged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LeftBy {
    cards: CardAmounts,
    methods: MethodAmounts,
}

impl Left {
    /// Expenses of accounts and statement payments.
    #[must_use]
    pub const fn total(&self) -> Money {
        self.total
    }

    /// The payments by card, the largest first.
    #[must_use]
    pub fn by_card(&self) -> &[CardAmount] {
        self.paid_by.cards.rows()
    }

    /// All of it by method, statement payments as the credit card.
    #[must_use]
    pub fn by_method(&self) -> &[MethodAmount] {
        self.paid_by.methods.rows()
    }

    /// All of it by tag, payments divided over what they paid.
    #[must_use]
    pub const fn by_tag(&self) -> &Tagged {
        &self.by_tag
    }
}

fn paid_charges(settled: &[Settled]) -> Vec<Charge> {
    let charges = settled.iter();
    let charges =
        charges.map(|paid| Charge::new(paid.card(), Share::new(Vec::new(), paid.amount())));
    charges.collect()
}

pub(super) fn left(scope: Scope<'_>) -> Result<Left, MoneyError> {
    let settled = scope.settled()?;
    let paid = paid_charges(&settled);
    let carded: Vec<Share> = paid.iter().map(|charge| charge.share().clone()).collect();
    let own = scope.expenses().map(|found| found.share().clone());
    let parts: Vec<Share> = own
        .chain(settled.into_iter().flat_map(Settled::into_parts))
        .collect();
    let accounts = scope.expenses().map(super::Expense::share);
    Ok(Left {
        total: total(scope.currency(), accounts.chain(carded.iter()))?,
        paid_by: LeftBy {
            cards: by_card(&scope.cards(), paid.iter())?,
            methods: methods(scope, &carded)?,
        },
        by_tag: by_tag(scope.currency(), &parts, scope.facts().details().tags())?,
    })
}

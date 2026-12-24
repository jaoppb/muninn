//! The blocks of a month in one currency: by card, by method, what left the accounts, the
//! statements that fall due and the transfers.

use muninn_core::money::{Currency, MoneyError};

use super::groups::{CardAmounts, MethodAmounts, by_card, by_method};
use super::left::left;
use super::listing::{Listed, falls, statements_due, transfers};
use super::payments::{Settled, interest, settled};
use super::{
    Card, CardAmount, Charge, Falling, Left, Method, MethodAmount, Month, MonthFacts, Share,
    Transfer,
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Spent {
    cards: CardAmounts,
    methods: MethodAmounts,
}

/// The blocks of one currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detail {
    spent: Spent,
    left: Left,
    listed: Listed,
}

impl Detail {
    /// What was spent by card, the largest first.
    #[must_use]
    pub fn by_card(&self) -> &[CardAmount] {
        self.spent.cards.rows()
    }

    /// What was spent by method, the largest first.
    #[must_use]
    pub fn by_method(&self) -> &[MethodAmount] {
        self.spent.methods.rows()
    }

    /// What left the accounts.
    #[must_use]
    pub const fn left(&self) -> &Left {
        &self.left
    }

    /// The statements due, soonest first.
    #[must_use]
    pub fn statements_due(&self) -> &[Falling] {
        self.listed.due()
    }

    /// The transfers, newest first.
    #[must_use]
    pub fn transfers(&self) -> &[Transfer] {
        self.listed.transfers()
    }
}

/// What the month is, in one currency.
#[derive(Clone, Copy)]
pub(super) struct Scope<'facts> {
    month: Month,
    currency: Currency,
    facts: &'facts MonthFacts,
}

impl<'facts> Scope<'facts> {
    pub(super) const fn month(self) -> Month {
        self.month
    }

    pub(super) const fn currency(self) -> Currency {
        self.currency
    }

    pub(super) const fn facts(self) -> &'facts MonthFacts {
        self.facts
    }

    pub(super) fn cards(self) -> Vec<&'facts Card> {
        let cards = self.facts.details().cards().iter();
        let cards = cards.map(super::CardStatements::card);
        cards
            .filter(|card| card.currency() == self.currency)
            .collect()
    }

    pub(super) fn expenses(self) -> impl Iterator<Item = &'facts super::Expense> {
        let every = self.facts.details().entries().expenses().iter();
        every.filter(move |found| found.share().amount().currency() == self.currency)
    }

    /// The purchases on cards of the month and the interest charged in it.
    pub(super) fn charges(self) -> Vec<Charge> {
        let every = self.facts.details().entries().charges().iter().cloned();
        let every = every.chain(interest(self.month, self.facts.details()));
        every
            .filter(|found| found.share().amount().currency() == self.currency)
            .collect()
    }

    pub(super) fn settled(self) -> Result<Vec<Settled>, MoneyError> {
        let mut found = settled(self.month, self.facts.details())?;
        found.retain(|paid| paid.amount().currency() == self.currency);
        Ok(found)
    }
}

/// Expenses of accounts by method, with what `carded` adds on the credit card.
pub(super) fn methods(scope: Scope<'_>, carded: &[Share]) -> Result<MethodAmounts, MoneyError> {
    let accounts = scope.expenses();
    let accounts = accounts.map(|found| MethodAmount::new(found.method(), found.share().amount()));
    let cards = carded.iter();
    let cards = cards.map(|share| MethodAmount::new(Method::CreditCard, share.amount()));
    by_method(accounts.chain(cards))
}

fn spent(scope: Scope<'_>) -> Result<Spent, MoneyError> {
    let charges = scope.charges();
    let carded: Vec<Share> = charges
        .iter()
        .map(|charge| charge.share().clone())
        .collect();
    Ok(Spent {
        cards: by_card(&scope.cards(), charges.iter())?,
        methods: methods(scope, &carded)?,
    })
}

impl Detail {
    pub(super) fn computed(
        month: Month,
        facts: &MonthFacts,
        currency: Currency,
    ) -> Result<Self, MoneyError> {
        let scope = Scope {
            month,
            currency,
            facts,
        };
        Ok(Self {
            spent: spent(scope)?,
            left: left(scope)?,
            listed: Listed::new(statements_due(scope), transfers(scope)),
        })
    }
}

/// The currencies `facts` has something to show in that neither an account row nor a card
/// total brings.
pub(super) fn currencies(month: Month, facts: &MonthFacts) -> Result<Vec<Currency>, MoneyError> {
    let details = facts.details();
    let paid = settled(month, details)?
        .into_iter()
        .map(|paid| paid.amount().currency());
    let cards = details
        .cards()
        .iter()
        .filter(|card| falls(month, card).next().is_some());
    let due = cards.map(|card| card.card().currency());
    let moved = details.entries().transfers().iter();
    let moved = moved.map(|moved| moved.amount().currency());
    Ok(paid.chain(due).chain(moved).collect())
}

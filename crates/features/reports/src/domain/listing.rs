//! What a month lists one by one: the statements due and the transfers.

use super::detail::Scope;
use super::{AccountFacts, AccountId, Card, CardStatements, Label, Month, Moved, StatementDue};

/// A statement that falls due in the month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Falling {
    card: Card,
    due: StatementDue,
}

impl Falling {
    /// Its card.
    #[must_use]
    pub const fn card(&self) -> &Card {
        &self.card
    }

    /// Its dates, sums and status.
    #[must_use]
    pub const fn due(&self) -> StatementDue {
        self.due
    }
}

/// An account as a transfer names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Party {
    account: AccountId,
    label: Label,
}

impl Party {
    /// Its id.
    #[must_use]
    pub const fn account_id(&self) -> AccountId {
        self.account
    }

    /// Its name, icon and whether it is archived.
    #[must_use]
    pub const fn label(&self) -> &Label {
        &self.label
    }
}

/// A transfer of the month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    moved: Moved,
    source: Party,
    destination: Party,
}

impl Transfer {
    /// What moved and when.
    #[must_use]
    pub const fn moved(&self) -> Moved {
        self.moved
    }

    /// The account it left.
    #[must_use]
    pub const fn source(&self) -> &Party {
        &self.source
    }

    /// The account it reached.
    #[must_use]
    pub const fn destination(&self) -> &Party {
        &self.destination
    }
}

/// What a month lists one by one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Listed {
    due: Fallings,
    transfers: Transfers,
}

impl Listed {
    pub(super) const fn new(due: Fallings, transfers: Transfers) -> Self {
        Self { due, transfers }
    }

    pub(super) fn due(&self) -> &[Falling] {
        &self.due.0
    }

    pub(super) fn transfers(&self) -> &[Transfer] {
        &self.transfers.0
    }
}

/// The statements due.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Fallings(Vec<Falling>);

/// The transfers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Transfers(Vec<Transfer>);

pub(super) fn falls(month: Month, card: &CardStatements) -> impl Iterator<Item = Falling> + '_ {
    let dues = card.dues().iter().copied();
    let dues = dues.filter(move |due| Month::containing(due.dates().due()) == month);
    dues.map(move |due| Falling {
        card: card.card().clone(),
        due,
    })
}

pub(super) fn statements_due(scope: Scope<'_>) -> Fallings {
    let cards = scope.facts().details().cards().iter();
    let cards = cards.filter(|card| card.card().currency() == scope.currency());
    let mut due: Vec<Falling> = cards.flat_map(|card| falls(scope.month(), card)).collect();
    due.sort_by_key(|found| (found.due.dates().due(), found.card.card_id()));
    Fallings(due)
}

fn party(accounts: &[AccountFacts], account_id: AccountId) -> Option<Party> {
    let mut found = accounts.iter().map(AccountFacts::account);
    let account = found.find(|account| account.account_id() == account_id)?;
    Some(Party {
        account: account_id,
        label: account.label().clone(),
    })
}

fn transfer(accounts: &[AccountFacts], moved: Moved) -> Option<Transfer> {
    Some(Transfer {
        moved,
        source: party(accounts, moved.route().source())?,
        destination: party(accounts, moved.route().destination())?,
    })
}

pub(super) fn transfers(scope: Scope<'_>) -> Transfers {
    let every = scope
        .facts()
        .details()
        .entries()
        .transfers()
        .iter()
        .copied();
    let every = every.filter(|moved| moved.amount().currency() == scope.currency());
    let accounts = scope.facts().accounts();
    let mut found: Vec<Transfer> = every
        .filter_map(|moved| transfer(accounts, moved))
        .collect();
    found.sort_by_key(|found| std::cmp::Reverse((found.moved.date(), found.moved.transfer())));
    Transfers(found)
}

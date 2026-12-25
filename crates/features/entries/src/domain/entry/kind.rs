//! The kinds of entries.

use std::fmt;

use muninn_core::event_store::AggregateId;
use muninn_core::typed_id;

use super::MethodKind;
use crate::domain::{ItemKind, PlaceKind, SourceKind};

typed_id! {
    /// The id of an entry.
    EntryId
    /// The id of a bank account, which the `accounts` slice owns.
    AccountId
    /// The id of a credit card, which the `cards` slice owns.
    CardId
}

/// What an entry was paid from, or received into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaidFrom {
    /// A bank account, whose balance the entry moves.
    Account(AccountId),
    /// A credit card, whose limit an expense uses. It moves no balance.
    CreditCard(CardId),
}

impl From<AccountId> for PaidFrom {
    fn from(account: AccountId) -> Self {
        Self::Account(account)
    }
}

impl From<CardId> for PaidFrom {
    fn from(card: CardId) -> Self {
        Self::CreditCard(card)
    }
}

impl PaidFrom {
    /// The bank account, if it was one.
    #[must_use]
    pub const fn account(self) -> Option<AccountId> {
        match self {
            Self::Account(account) => Some(account),
            Self::CreditCard(_) => None,
        }
    }

    /// The card, if it was one.
    #[must_use]
    pub const fn card(self) -> Option<CardId> {
        match self {
            Self::CreditCard(card) => Some(card),
            Self::Account(_) => None,
        }
    }
}

/// Which way the money of a kind of entry goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Into the account.
    Inflow,
    /// Out of it.
    Outflow,
}

impl Flow {
    /// What `minor_units`, above zero, adds to a balance.
    #[must_use]
    pub const fn signed(self, minor_units: i64) -> i64 {
        match self {
            Self::Inflow => minor_units,
            Self::Outflow => minor_units.saturating_neg(),
        }
    }
}

/// What tells one kind of entry from another.
pub trait EntryKind: Copy + fmt::Debug + Eq + Send + Sync + 'static {
    /// The named item on the other side: the place of an expense, the source of an income.
    type Counterparty: ItemKind<ItemId: AggregateId>;

    /// The stored stream type. It never changes.
    const STREAM_TYPE: &'static str;
    /// Which way its money goes.
    const FLOW: Flow;

    /// Whether such an entry can be paid by `method`.
    fn accepts(method: MethodKind) -> bool;
}

/// The id of the counterparty of a kind.
pub type CounterpartyId<K> = <<K as EntryKind>::Counterparty as ItemKind>::ItemId;

/// Money leaving a bank account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpenseKind;

impl EntryKind for ExpenseKind {
    type Counterparty = PlaceKind;

    const STREAM_TYPE: &'static str = "entries.expense";
    const FLOW: Flow = Flow::Outflow;

    /// A payroll pays people, it does not pay for them.
    fn accepts(method: MethodKind) -> bool {
        method != MethodKind::Payroll
    }
}

/// Money entering a bank account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IncomeKind;

impl EntryKind for IncomeKind {
    type Counterparty = SourceKind;

    const STREAM_TYPE: &'static str = "entries.income";
    const FLOW: Flow = Flow::Inflow;

    /// A debit card pays, it does not receive.
    fn accepts(method: MethodKind) -> bool {
        method != MethodKind::Debit
    }
}

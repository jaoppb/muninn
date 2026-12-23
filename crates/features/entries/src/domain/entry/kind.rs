//! The kinds of entries.

use std::fmt;

use muninn_core::event_store::AggregateId;
use muninn_core::typed_id;

use crate::domain::{ItemKind, PlaceKind};

typed_id! {
    /// The id of an entry.
    EntryId
    /// The id of a bank account, which the `accounts` slice owns.
    AccountId
}

/// What tells one kind of entry from another.
pub trait EntryKind: Copy + fmt::Debug + Eq + Send + Sync + 'static {
    /// The named item on the other side: the place of an expense, the source of an income.
    type Counterparty: ItemKind<ItemId: AggregateId>;

    /// The stored stream type. It never changes.
    const STREAM_TYPE: &'static str;
}

/// The id of the counterparty of a kind.
pub type CounterpartyId<K> = <<K as EntryKind>::Counterparty as ItemKind>::ItemId;

/// Money leaving a bank account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpenseKind;

impl EntryKind for ExpenseKind {
    type Counterparty = PlaceKind;

    const STREAM_TYPE: &'static str = "entries.expense";
}

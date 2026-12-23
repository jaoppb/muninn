//! Entries on SQLite: the event codec, the read model, its tables, the repository and the sums.

mod codec;
mod flows;
mod read_model;
mod repository;
mod row;

use std::marker::PhantomData;

use muninn_shared::store::Store;
use muninn_shared::store::events::EventCodec;

pub use codec::ExpenseCodec;
pub use flows::SqliteFlows;
pub use read_model::{EntriesReadModel, ExpensesReadModel};

use crate::domain::{EntryEvent, EntryKind, ExpenseKind};

/// A kind of entry as SQLite keeps it.
pub trait SqliteEntryKind: EntryKind {
    /// The value of the `kind` column.
    const KIND: &'static str;
    /// The name of its read model.
    const READ_MODEL: &'static str;
    /// The stored types of its events: registered, amended and voided.
    const EVENTS: [&'static str; 3];
    /// The codec of its events.
    type Codec: EventCodec<EntryEvent<Self>> + Copy + Default + Send + Sync + 'static;
}

impl SqliteEntryKind for ExpenseKind {
    const KIND: &'static str = "expense";
    const READ_MODEL: &'static str = "entries.expenses";
    const EVENTS: [&'static str; 3] = [
        "entries.ExpenseRegistered",
        "entries.ExpenseAmended",
        "entries.ExpenseVoided",
    ];
    type Codec = ExpenseCodec;
}

/// Entries of one kind in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteEntries<K> {
    store: Store,
    kind: PhantomData<K>,
}

/// Expenses in the database.
pub type SqliteExpenses = SqliteEntries<ExpenseKind>;

impl<K: SqliteEntryKind> SqliteEntries<K> {
    /// Over `store`, which must have the slice's migrations and the read model of the kind.
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self {
            store,
            kind: PhantomData,
        }
    }
}

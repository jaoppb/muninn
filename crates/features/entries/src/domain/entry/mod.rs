//! An entry: money that left or entered a bank account. The kinds share everything but who is on
//! the other side, which each [`EntryKind`] says.

mod aggregate;
mod kind;
mod profile;
mod value;

pub use aggregate::{Entry, EntryError, EntryEvent, EntryState};
pub use kind::{AccountId, CounterpartyId, EntryId, EntryKind, ExpenseKind, Flow, IncomeKind};
pub use profile::{EntryKey, EntryProfile};
pub use value::{
    Amount, Description, EntryDetails, InvalidAmount, InvalidNote, Note, Posting, TagSet,
    TooManyTags,
};

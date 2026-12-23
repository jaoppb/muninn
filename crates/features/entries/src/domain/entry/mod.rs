//! An entry: money that left or entered a bank account. The kinds share everything but who is on
//! the other side, which each [`EntryKind`] says.

mod aggregate;
mod description;
mod kind;
mod method;
mod profile;
mod value;

pub use aggregate::{Entry, EntryError, EntryEvent, EntryState};
pub use description::Description;
pub use kind::{AccountId, CounterpartyId, EntryId, EntryKind, ExpenseKind, Flow, IncomeKind};
pub use method::{MethodKind, MethodNotAccepted, PaymentMethod};
pub use profile::{EntryKey, EntryProfile};
pub use value::{
    Amount, EntryDetails, InvalidAmount, InvalidNote, Note, Posting, TagSet, TooManyTags,
};

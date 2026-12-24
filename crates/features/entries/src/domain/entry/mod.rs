//! An entry: money that left a bank account or was charged on a card, or that entered an account. The kinds share everything but who is on
//! the other side, which each [`EntryKind`] says.

mod aggregate;
mod description;
mod kind;
mod method;
mod profile;
mod value;

pub use aggregate::{Entry, EntryError, EntryEvent, EntryState};
pub use description::Description;
pub use kind::{
    AccountId, CardId, CounterpartyId, EntryId, EntryKind, ExpenseKind, Flow, IncomeKind, PaidFrom,
};
pub use method::{MethodKind, MethodNotAccepted, PaymentMethod};
pub use profile::{EntryKey, EntryProfile};
pub use value::{Amount, EntryDetails, Inconsistency, InvalidAmount, Posting, TagSet, TooManyTags};

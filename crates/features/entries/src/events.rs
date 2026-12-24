//! The events of this slice, as the read side of `reports` sees them (ADR 0001).

use crate::adapters::sqlite::{SqliteEntryKind, SqliteKind};

pub use crate::adapters::sqlite::{
    ExpenseCodec, INTEREST_TAG_CHOSEN, IncomeCodec, InterestCodec, REFUND_TYPES, RefundCodec,
    TagCodec,
};
pub use crate::domain::{
    AccountId, Amount, CardId, CounterpartyId, Description, Entry, EntryDetails, EntryEvent,
    EntryId, EntryKind, ExpenseKind, Flow, IncomeKind, InterestChoice, InterestEvent, InterestId,
    Item, ItemEvent, ItemKind, Label, MethodKind, Name, PaidFrom, PaymentMethod, PlaceId, Posting,
    Refund, RefundDetails, RefundEvent, RefundId, RefundTerms, Refunds, Registration, TagId,
    TagKind, TagSet,
};

/// The stored types of the expense events: registered, amended and voided.
pub const EXPENSE_TYPES: [&str; 3] = <ExpenseKind as SqliteEntryKind>::EVENTS;
/// The stored types of the income events: registered, amended and voided.
pub const INCOME_TYPES: [&str; 3] = <IncomeKind as SqliteEntryKind>::EVENTS;
/// The stored types of the tag events: created, renamed, archived, unarchived, icon changed and
/// color changed.
pub const TAG_TYPES: [&str; 6] = <TagKind as SqliteKind>::EVENTS;

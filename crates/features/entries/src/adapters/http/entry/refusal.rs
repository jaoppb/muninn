//! From a refused use case on an entry to an error body.

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use super::super::refusal::{port, write};
use crate::application::{EntryRefusal, Reference, ReferenceRefusal, WriteError};
use crate::domain::EntryError;

/// The words of a kind's counterparty.
#[derive(Clone, Copy)]
pub(super) struct Counterparty {
    field: &'static str,
    account: &'static str,
    unknown: ErrorCode,
    archived: ErrorCode,
}

impl Counterparty {
    /// The one the body names in `field`.
    pub(super) const fn new(field: &'static str, unknown: ErrorCode) -> Self {
        Self {
            field,
            account: "accountId",
            unknown,
            archived: unknown,
        }
    }

    /// The same, for a kind whose body names its account in `field`.
    pub(super) const fn account_in(mut self, field: &'static str) -> Self {
        self.account = field;
        self
    }

    /// The same, answering `code` when it is archived.
    pub(super) const fn archived_as(mut self, code: ErrorCode) -> Self {
        self.archived = code;
        self
    }
}

fn reference(refusal: ReferenceRefusal, counterparty: Counterparty) -> Failure {
    use ReferenceRefusal::{Archived, Currency, Unknown};
    match refusal {
        Unknown(Reference::Account) => ErrorCode::UnknownAccount.naming(counterparty.account),
        Archived(Reference::Account) => ErrorCode::AccountArchived.naming(counterparty.account),
        Unknown(Reference::Card) => ErrorCode::UnknownCard.naming("paidFrom.cardId"),
        Archived(Reference::Card) => ErrorCode::CardArchived.naming("paidFrom.cardId"),
        Unknown(Reference::Counterparty) => counterparty.unknown.naming(counterparty.field),
        Archived(Reference::Counterparty) => counterparty.archived.naming(counterparty.field),
        Unknown(Reference::Tag) => ErrorCode::UnknownTag.naming("tagIds"),
        Archived(Reference::Tag) => ErrorCode::TagArchived.naming("tagIds"),
        Currency => ErrorCode::CurrencyMismatch.naming("value"),
    }
}

/// The answer to `error`.
pub(super) fn refusal(error: &EntryRefusal, counterparty: Counterparty) -> Failure {
    match error {
        EntryRefusal::Unknown => ErrorCode::NotFound.into(),
        EntryRefusal::State(EntryError::Voided) => ErrorCode::EntryVoided.into(),
        EntryRefusal::State(_) => ErrorCode::InternalError.into(),
        EntryRefusal::Reference(refused) => reference(*refused, counterparty),
        EntryRefusal::StatementClosed => ErrorCode::StatementClosed.into(),
        EntryRefusal::Refunded => ErrorCode::ExpenseRefunded.into(),
        EntryRefusal::PartTooSmall => ErrorCode::InvalidAmount.naming("value"),
        EntryRefusal::Write(error) => write(error),
        EntryRefusal::Port(error) => port(error),
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused(
    error: &EntryRefusal,
    seen: Precondition,
    counterparty: Counterparty,
) -> Failure {
    match error {
        EntryRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other, counterparty),
    }
}

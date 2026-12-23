//! From a refused use case on a transfer to an error body.

use muninn_shared::http::{ErrorCode, Failure, Precondition};

use super::super::refusal::{port, write};
use crate::application::{Side, TransferReferenceRefusal, TransferRefusal, WriteError};
use crate::domain::TransferError;

const fn field(side: Side) -> &'static str {
    match side {
        Side::Source => "sourceAccountId",
        Side::Destination => "destinationAccountId",
    }
}

fn reference(refusal: TransferReferenceRefusal) -> Failure {
    use TransferReferenceRefusal as Refused;
    match refusal {
        Refused::UnknownAccount(side) => ErrorCode::UnknownAccount.naming(field(side)),
        Refused::ArchivedAccount(side) => ErrorCode::AccountArchived.naming(field(side)),
        Refused::ValueCurrency => ErrorCode::CurrencyMismatch.naming("value"),
        Refused::AccountCurrencies => ErrorCode::CurrencyMismatch.naming("destinationAccountId"),
        Refused::UnknownTag => ErrorCode::UnknownTag.naming("tagIds"),
        Refused::ArchivedTag => ErrorCode::TagArchived.naming("tagIds"),
    }
}

/// The answer to `error`.
pub(super) fn refusal(error: &TransferRefusal) -> Failure {
    match error {
        TransferRefusal::Unknown => ErrorCode::NotFound.into(),
        TransferRefusal::State(TransferError::Voided) => ErrorCode::TransferVoided.into(),
        TransferRefusal::State(_) => ErrorCode::InternalError.into(),
        TransferRefusal::Reference(refused) => reference(*refused),
        TransferRefusal::Write(error) => write(error),
        TransferRefusal::Port(error) => port(error),
    }
}

/// The answer to a refused action: a stale version answers as the request stated it.
pub(super) fn refused(error: &TransferRefusal, seen: Precondition) -> Failure {
    match error {
        TransferRefusal::Write(WriteError::Stale) => seen.stale(),
        other => refusal(other),
    }
}

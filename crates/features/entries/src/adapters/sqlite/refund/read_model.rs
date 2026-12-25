//! `entries.refunds`: one row per refund, from the events of each purchase's refunds.

use muninn_core::calendar::Instant;
use muninn_core::event_store::Cause;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::codec::{REFUND_TYPES, RefundCodec};
use crate::domain::{RefundDetails, RefundEvent, RefundId, Registration};

/// The read model of refunds.
#[derive(Debug, Clone, Copy, Default)]
pub struct RefundsReadModel;

fn decoded(event: &StoredEvent) -> Result<RefundEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the refund is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    RefundCodec.decode(record)
}

fn insert(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    registration: &Registration,
) -> Result<(), Cause> {
    let row = params![
        registration.refund_id().to_string(),
        stream.owner().to_string(),
        stream.stream_id().to_string(),
        registration.card().to_string(),
    ];
    transaction.execute(
        "INSERT INTO entries_refunds (refund_id, owner_id, expense_id, card_id, minor_units,
             currency, date, posted_on, rule, version)
         VALUES (?1, ?2, ?3, ?4, 1, '', '', '', '', 0)",
        row,
    )?;
    restate(
        transaction,
        registration.refund_id(),
        registration.details(),
    )
}

fn restate(
    transaction: &Transaction<'_>,
    refund: RefundId,
    details: &RefundDetails,
) -> Result<(), Cause> {
    let money = details.amount().money();
    let row = params![
        money.minor_units(),
        money.currency().code(),
        details.date().to_string(),
        details.posted().to_string(),
        details.terms().rule().code(),
        details.terms().note().map(crate::domain::Note::as_str),
        refund.to_string(),
    ];
    transaction.execute(
        "UPDATE entries_refunds SET minor_units = ?1, currency = ?2, date = ?3, posted_on = ?4,
             rule = ?5, note = ?6 WHERE refund_id = ?7",
        row,
    )?;
    Ok(())
}

fn void(transaction: &Transaction<'_>, refund: RefundId, happened: Instant) -> Result<(), Cause> {
    let row = params![happened.unix_millis(), refund.to_string()];
    let query = "UPDATE entries_refunds SET voided_at = ?1 WHERE refund_id = ?2";
    transaction.execute(query, row)?;
    Ok(())
}

const fn happened(event: &StoredEvent) -> Instant {
    event.envelope().context().occurred_at()
}

/// Every refund of the purchase is shown at the version of the stream.
fn versioned(transaction: &Transaction<'_>, stream: &StreamPosition) -> Result<(), Cause> {
    let row = params![
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE entries_refunds SET version = ?1 WHERE expense_id = ?2";
    transaction.execute(query, row)?;
    Ok(())
}

impl ReadModel for RefundsReadModel {
    fn name(&self) -> &'static str {
        "entries.refunds"
    }

    fn revision(&self) -> u32 {
        2
    }

    fn event_types(&self) -> &'static [&'static str] {
        &REFUND_TYPES
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let stream = event.envelope().stream();
        match decoded(event)? {
            RefundEvent::Registered(registration) => insert(transaction, stream, &registration)?,
            RefundEvent::Amended(refund, details) => restate(transaction, refund, &details)?,
            RefundEvent::Voided(refund) => void(transaction, refund, happened(event))?,
        }
        versioned(transaction, stream)
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM entries_refunds", [])?;
        Ok(())
    }
}

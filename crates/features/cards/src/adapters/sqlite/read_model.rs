//! `cards.credit_cards`: one row per card, from the card's own events.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::codec::{ARCHIVED, CardCodec, EDITED, REGISTERED};
use super::cycles;
use crate::domain::{CardDetails, CardEvent};

/// The read model of credit cards.
#[derive(Debug, Clone, Copy, Default)]
pub struct CardsReadModel;

fn decoded(event: &StoredEvent) -> Result<CardEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the card is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    CardCodec.decode(record)
}

fn insert(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &CardDetails,
) -> Result<(), Cause> {
    let limit = details.limit().money();
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        details.name().as_str(),
        details.issuer().as_str(),
        limit.minor_units(),
        limit.currency().code(),
        details.cycle().closing().get(),
        details.cycle().due().get(),
        i64::try_from(stream.version().get().get())?,
    ];
    let query = "INSERT INTO cards_credit_cards (card_id, owner_id, name, issuer,
                 limit_minor_units, currency, closing_day, due_day, archived, version)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, ?9)";
    transaction.execute(query, row)?;
    Ok(())
}

/// The currency never changes, so it is not written again.
fn replace(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &CardDetails,
) -> Result<(), Cause> {
    let row = params![
        details.name().as_str(),
        details.issuer().as_str(),
        details.limit().money().minor_units(),
        details.cycle().closing().get(),
        details.cycle().due().get(),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE cards_credit_cards SET name = ?1, issuer = ?2, limit_minor_units = ?3,
                 closing_day = ?4, due_day = ?5, version = ?6 WHERE card_id = ?7";
    transaction.execute(query, row)?;
    Ok(())
}

fn archive(transaction: &Transaction<'_>, stream: &StreamPosition) -> Result<(), Cause> {
    let row = params![
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE cards_credit_cards SET archived = 1, version = ?1 WHERE card_id = ?2";
    transaction.execute(query, row)?;
    Ok(())
}

fn registered(
    transaction: &Transaction<'_>,
    event: &StoredEvent,
    details: &CardDetails,
) -> Result<(), Cause> {
    insert(transaction, event.envelope().stream(), details)?;
    cycles::record(transaction, event, details)
}

fn edited(
    transaction: &Transaction<'_>,
    event: &StoredEvent,
    details: &CardDetails,
) -> Result<(), Cause> {
    replace(transaction, event.envelope().stream(), details)?;
    cycles::record(transaction, event, details)
}

impl ReadModel for CardsReadModel {
    fn name(&self) -> &'static str {
        "cards.credit_cards"
    }

    fn revision(&self) -> u32 {
        3
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[REGISTERED, EDITED, ARCHIVED]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let stream = event.envelope().stream();
        match decoded(event)? {
            CardEvent::Registered(details) => registered(transaction, event, &details),
            CardEvent::Edited(details) => edited(transaction, event, &details),
            CardEvent::Archived => archive(transaction, stream),
        }
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM cards_cycles", [])?;
        transaction.execute("DELETE FROM cards_credit_cards", [])?;
        Ok(())
    }
}

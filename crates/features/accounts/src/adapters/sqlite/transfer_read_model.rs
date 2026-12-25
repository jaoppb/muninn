//! `accounts.transfers`: one row per transfer and one per tag on it.

use muninn_core::calendar::Instant;
use muninn_core::event_store::Cause;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::transfer_codec::{AMENDED, REGISTERED, TransferCodec, VOIDED};
use crate::domain::{Note, SearchKey, TransferDetails, TransferEvent};

/// The read model of transfers.
#[derive(Debug, Clone, Copy, Default)]
pub struct TransfersReadModel;

fn decoded(event: &StoredEvent) -> Result<TransferEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the transfer is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    TransferCodec.decode(record)
}

fn version(stream: &StreamPosition) -> Result<i64, Cause> {
    Ok(i64::try_from(stream.version().get().get())?)
}

fn tag(
    transaction: &Transaction<'_>,
    transfer_id: &str,
    details: &TransferDetails,
) -> Result<(), Cause> {
    let emptied = "DELETE FROM accounts_transfer_tags WHERE transfer_id = ?1";
    transaction.execute(emptied, [transfer_id])?;
    let query = "INSERT INTO accounts_transfer_tags (transfer_id, tag_id) VALUES (?1, ?2)";
    for tag_id in details.annotation().tags().iter() {
        transaction.execute(query, [transfer_id, &tag_id.to_string()])?;
    }
    Ok(())
}

const PUT: &str = "INSERT INTO accounts_transfers (transfer_id, owner_id, source_account_id,
         destination_account_id, minor_units, currency, date, note, note_key, version)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
     ON CONFLICT (transfer_id) DO UPDATE SET source_account_id = ?3,
         destination_account_id = ?4, minor_units = ?5, currency = ?6, date = ?7, note = ?8,
         note_key = ?9, version = ?10";

/// Inserts the transfer or replaces its values.
fn put(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &TransferDetails,
) -> Result<(), Cause> {
    let movement = details.movement();
    let money = movement.amount().money();
    let note = details.annotation().note().map(Note::as_str);
    let note_key = note.and_then(SearchKey::parse);
    let transfer_id = stream.stream_id().to_string();
    let row = params![
        transfer_id,
        stream.owner().to_string(),
        movement.route().source().to_string(),
        movement.route().destination().to_string(),
        money.minor_units(),
        money.currency().code(),
        movement.date().to_string(),
        note,
        note_key.as_ref().map(SearchKey::as_str),
        version(stream)?,
    ];
    transaction.execute(PUT, row)?;
    tag(transaction, &transfer_id, details)
}

const VOID: &str =
    "UPDATE accounts_transfers SET voided_at = ?1, version = ?2 WHERE transfer_id = ?3";

fn void(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    happened: Instant,
) -> Result<(), Cause> {
    let row = params![
        happened.unix_millis(),
        version(stream)?,
        stream.stream_id().to_string(),
    ];
    transaction.execute(VOID, row)?;
    Ok(())
}

fn applied(transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
    let stream = event.envelope().stream();
    let details = match decoded(event)? {
        TransferEvent::Registered(details) | TransferEvent::Amended(details) => details,
        TransferEvent::Voided => {
            let happened = event.envelope().context().occurred_at();
            return void(transaction, stream, happened);
        }
    };
    put(transaction, stream, &details)
}

impl ReadModel for TransfersReadModel {
    fn name(&self) -> &'static str {
        "accounts.transfers"
    }

    fn revision(&self) -> u32 {
        2
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[REGISTERED, AMENDED, VOIDED]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        applied(transaction, event)
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM accounts_transfer_tags", [])?;
        transaction.execute("DELETE FROM accounts_transfers", [])?;
        Ok(())
    }
}

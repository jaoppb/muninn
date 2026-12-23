//! The transfer rows.

use muninn_accounts::events::{TransferDetails, TransferEvent};
use muninn_core::event_store::Cause;
use muninn_shared::store::events::StreamPosition;
use rusqlite::{Transaction, params};

const PUT: &str = "INSERT INTO reports_transfers (transfer_id, owner_id, source_account_id,
         destination_account_id, minor_units, currency, date, voided)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)
     ON CONFLICT (transfer_id) DO UPDATE SET source_account_id = ?3,
         destination_account_id = ?4, minor_units = ?5, currency = ?6, date = ?7";

fn put(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &TransferDetails,
) -> rusqlite::Result<usize> {
    let movement = details.movement();
    let money = movement.amount().money();
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        movement.route().source().to_string(),
        movement.route().destination().to_string(),
        money.minor_units(),
        money.currency().code(),
        movement.date().to_string(),
    ];
    transaction.execute(PUT, row)
}

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    event: &TransferEvent,
) -> Result<(), Cause> {
    match event {
        TransferEvent::Registered(details) | TransferEvent::Amended(details) => {
            put(transaction, stream, details)
        }
        TransferEvent::Voided => transaction.execute(
            "UPDATE reports_transfers SET voided = 1 WHERE transfer_id = ?1",
            [stream.stream_id().to_string()],
        ),
    }?;
    Ok(())
}

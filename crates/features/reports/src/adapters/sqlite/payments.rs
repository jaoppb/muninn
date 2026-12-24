//! The statement payment rows.

use muninn_cards::events::{LedgerEvent, Payment};
use muninn_core::event_store::Cause;
use muninn_shared::store::events::StreamPosition;
use rusqlite::{Transaction, params};

use crate::adapters::changes::paid;

const PUT: &str = "INSERT INTO reports_card_payments (card_id, payment_id, owner_id, account_id,
         minor_units, currency, date, voided, closing, covered_minor_units, line_minor_units)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8, ?9, ?10)";

const DUE: &str = "INSERT INTO reports_card_due_dates (card_id, closing, owner_id, due)
     VALUES (?1, ?2, ?3, ?4)
     ON CONFLICT (card_id, closing) DO UPDATE SET due = ?4";

const VOID: &str = "UPDATE reports_card_payments SET voided = 1
     WHERE card_id = ?1 AND payment_id = ?2";

fn record(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    payment: &Payment,
) -> Result<(), Cause> {
    let posted = paid(payment);
    let carry = payment.settlement().carry();
    let row = params![
        stream.stream_id().to_string(),
        payment.payment_id().to_string(),
        stream.owner().to_string(),
        posted.account().map(|account| account.to_string()),
        posted.signed().minor_units(),
        posted.signed().currency().code(),
        posted.date().to_string(),
        payment.closing().to_string(),
        carry.map(|carry| carry.covered().minor_units()),
        carry.map(|carry| carry.line().minor_units()),
    ];
    transaction.execute(PUT, row)?;
    Ok(())
}

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    event: &LedgerEvent,
) -> Result<(), Cause> {
    let card_id = stream.stream_id().to_string();
    match event {
        LedgerEvent::PaymentRecorded(payment) => record(transaction, stream, payment)?,
        LedgerEvent::PaymentVoided(payment_id) => {
            transaction.execute(VOID, [card_id, payment_id.to_string()])?;
        }
        LedgerEvent::DueDateChanged(change) => {
            let row = params![
                card_id,
                change.closing().to_string(),
                stream.owner().to_string(),
                change.due().to_string(),
            ];
            transaction.execute(DUE, row)?;
        }
    }
    Ok(())
}

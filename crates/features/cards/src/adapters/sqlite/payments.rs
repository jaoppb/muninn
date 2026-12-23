//! `cards.statement_payments`: what each payment took from a bank account.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Connection, Transaction, params};

use super::ledger_codec::{DUE_CHANGED, LedgerCodec, PAID, VOIDED};
use crate::application::PaidQuery;
use crate::domain::{LedgerEvent, Payment, PaymentId};

/// The read model of statement payments.
#[derive(Debug, Clone, Copy, Default)]
pub struct PaymentsReadModel;

fn decoded(event: &StoredEvent) -> Result<LedgerEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the statement is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    LedgerCodec.decode(record)
}

fn insert(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    payment: &Payment,
) -> rusqlite::Result<usize> {
    let amount = payment.settlement().amount();
    let row = params![
        stream.stream_id().to_string(),
        payment.payment_id().to_string(),
        stream.owner().to_string(),
        payment.funding().account().to_string(),
        amount.minor_units(),
        amount.currency().code(),
        payment.funding().date().to_string(),
    ];
    let query = "INSERT INTO cards_payments (card_id, payment_id, owner_id, account_id,
                 minor_units, currency, date, voided) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)";
    transaction.execute(query, row)
}

fn void(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    payment_id: PaymentId,
) -> rusqlite::Result<usize> {
    let row = params![stream.stream_id().to_string(), payment_id.to_string()];
    let query = "UPDATE cards_payments SET voided = 1 WHERE card_id = ?1 AND payment_id = ?2";
    transaction.execute(query, row)
}

impl ReadModel for PaymentsReadModel {
    fn name(&self) -> &'static str {
        "cards.statement_payments"
    }

    fn revision(&self) -> u32 {
        1
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[PAID, VOIDED, DUE_CHANGED]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let stream = event.envelope().stream();
        let written = match decoded(event)? {
            LedgerEvent::PaymentRecorded(payment) => insert(transaction, stream, &payment),
            LedgerEvent::PaymentVoided(payment_id) => void(transaction, stream, payment_id),
            LedgerEvent::DueDateChanged(_) => Ok(0),
        };
        written?;
        Ok(())
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM cards_payments", [])?;
        Ok(())
    }
}

const PAID_FROM: &str = "SELECT COALESCE(SUM(minor_units), 0) FROM cards_payments
    WHERE owner_id = ?1 AND account_id = ?2 AND date >= ?3 AND currency = ?4 AND voided = 0";

pub(super) fn paid_from(connection: &Connection, query: PaidQuery) -> rusqlite::Result<i64> {
    let row = params![
        query.owner().to_string(),
        query.account().to_string(),
        query.from().to_string(),
        query.currency().code(),
    ];
    connection.query_row(PAID_FROM, row, |found| found.get(0))
}

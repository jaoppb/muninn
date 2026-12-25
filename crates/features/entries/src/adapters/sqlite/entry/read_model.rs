//! One row per entry and one per tag on it, shared by the kinds and filled per kind.

use std::marker::PhantomData;

use muninn_core::calendar::Instant;
use muninn_core::event_store::Cause;
use muninn_core::money::InstallmentCount;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::SqliteEntryKind;
use super::method::column;
use crate::domain::{
    EntryDetails, EntryEvent, ExpenseKind, IncomeKind, PaymentMethod, Posting, SearchKey,
};

/// The read model of the entries of one kind.
#[derive(Debug, Clone, Copy)]
pub struct EntriesReadModel<K>(PhantomData<K>);

impl<K> Default for EntriesReadModel<K> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

/// The read model of the expenses.
pub type ExpensesReadModel = EntriesReadModel<ExpenseKind>;
/// The read model of the incomes.
pub type IncomesReadModel = EntriesReadModel<IncomeKind>;

fn decoded<K: SqliteEntryKind>(event: &StoredEvent) -> Result<EntryEvent<K>, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    K::Codec::default().decode(record)
}

fn version(stream: &StreamPosition) -> Result<i64, Cause> {
    Ok(i64::try_from(stream.version().get().get())?)
}

fn tag<K: SqliteEntryKind>(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &EntryDetails<K>,
) -> Result<(), Cause> {
    let entry_id = stream.stream_id().to_string();
    transaction.execute(
        "DELETE FROM entries_entry_tags WHERE kind = ?1 AND entry_id = ?2",
        [K::KIND, &entry_id],
    )?;
    let query = "INSERT INTO entries_entry_tags (kind, entry_id, tag_id) VALUES (?1, ?2, ?3)";
    for tag_id in details.description().tags().iter() {
        transaction.execute(query, params![K::KIND, entry_id, tag_id.to_string()])?;
    }
    Ok(())
}

const PUT: &str = "INSERT INTO entries_entries (entry_id, owner_id, kind, account_id,
         counterparty_id, minor_units, currency, date, note, version, note_key, method,
         method_due_date, card_id)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
     ON CONFLICT (kind, entry_id) DO UPDATE SET account_id = ?4, counterparty_id = ?5,
         minor_units = ?6, currency = ?7, date = ?8, note = ?9, version = ?10, note_key = ?11,
         method = ?12, method_due_date = ?13, card_id = ?14";

const SPLIT: &str = "UPDATE entries_entries SET installments = ?1, installments_kept = ?2,
         installments_total = ?3 WHERE kind = ?4 AND entry_id = ?5";

/// Writes the installment columns of the row.
fn split<K: SqliteEntryKind>(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    posting: &Posting,
) -> Result<(), Cause> {
    let plan = posting.plan();
    let kept = plan.cancelled_after();
    let total = kept.map(|_| plan.total(posting.amount().money()).minor_units());
    let row = params![
        plan.count().get(),
        kept.map(InstallmentCount::get),
        total,
        K::KIND,
        stream.stream_id().to_string(),
    ];
    transaction.execute(SPLIT, row)?;
    Ok(())
}

/// Inserts the entry or replaces its values.
fn put<K: SqliteEntryKind>(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &EntryDetails<K>,
) -> Result<(), Cause> {
    let (posting, description) = (details.posting(), details.description());
    let money = posting.amount().money();
    let counterparty: muninn_core::Uuid = description.counterparty().into();
    let note = description.note().map(crate::domain::Note::as_str);
    let note_key = note.and_then(SearchKey::parse);
    let method = description.method();
    let due_date = method.and_then(PaymentMethod::due_date);
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        K::KIND,
        posting.paid_from().account().map(|found| found.to_string()),
        counterparty.to_string(),
        money.minor_units(),
        money.currency().code(),
        posting.date().to_string(),
        note,
        version(stream)?,
        note_key.as_ref().map(SearchKey::as_str),
        method.map(|method| column(method.kind())),
        due_date.map(|date| date.to_string()),
        posting.paid_from().card().map(|found| found.to_string()),
    ];
    transaction.execute(PUT, row)?;
    tag(transaction, stream, details)
}

const VOID: &str = "UPDATE entries_entries SET voided_at = ?1, version = ?2
     WHERE kind = ?3 AND entry_id = ?4";

fn void<K: SqliteEntryKind>(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    happened: Instant,
) -> Result<(), Cause> {
    let row = params![
        happened.unix_millis(),
        version(stream)?,
        K::KIND,
        stream.stream_id().to_string(),
    ];
    transaction.execute(VOID, row)?;
    Ok(())
}

fn applied<K: SqliteEntryKind>(
    transaction: &Transaction<'_>,
    event: &StoredEvent,
) -> Result<(), Cause> {
    let stream = event.envelope().stream();
    let details = match decoded::<K>(event)? {
        EntryEvent::Registered(details) | EntryEvent::Amended(details) => details,
        EntryEvent::Voided => {
            let happened = event.envelope().context().occurred_at();
            return void::<K>(transaction, stream, happened);
        }
    };
    put(transaction, stream, &details)?;
    split::<K>(transaction, stream, details.posting())
}

impl<K: SqliteEntryKind> ReadModel for EntriesReadModel<K> {
    fn name(&self) -> &'static str {
        K::READ_MODEL
    }

    fn revision(&self) -> u32 {
        6
    }

    fn event_types(&self) -> &'static [&'static str] {
        &K::EVENTS
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        applied::<K>(transaction, event)
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM entries_entry_tags WHERE kind = ?1", [K::KIND])?;
        transaction.execute("DELETE FROM entries_entries WHERE kind = ?1", [K::KIND])?;
        Ok(())
    }
}

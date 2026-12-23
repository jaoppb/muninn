//! `reports.months`: every table of the slice, from the events of accounts, tags and entries.

use muninn_accounts::events::{AccountCodec, BankAccount};
use muninn_core::event_store::{Aggregate, Cause};
use muninn_entries::events::{
    Entry, ExpenseCodec, ExpenseKind, IncomeCodec, IncomeKind, Item, TagCodec, TagKind,
};
use muninn_shared::store::events::{EventCodec, RecordedEvent, StoredEvent, StoredPayload};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::Transaction;

use super::{accounts, entries, tags};
use crate::adapters::changes::entry_change;

/// The types of every event a month is made of.
const TYPES: [&str; 14] = {
    let [opened, renamed, corrected, archived] = muninn_accounts::events::EVENT_TYPES;
    let [spent, respent, unspent] = muninn_entries::events::EXPENSE_TYPES;
    let [earned, reearned, unearned] = muninn_entries::events::INCOME_TYPES;
    let [created, retitled, shelved, unshelved] = muninn_entries::events::TAG_TYPES;
    [
        opened, renamed, corrected, archived, spent, respent, unspent, earned, reearned, unearned,
        created, retitled, shelved, unshelved,
    ]
};

const TABLES: [&str; 7] = [
    "reports_accounts",
    "reports_tags",
    "reports_entries",
    "reports_entry_tags",
    "reports_account_totals",
    "reports_tag_totals",
    "reports_overlaps",
];

/// The read model of the months.
#[derive(Debug, Clone, Copy, Default)]
pub struct MonthsReadModel;

fn decoded<E>(codec: &impl EventCodec<E>, event: &StoredEvent) -> Result<E, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    codec.decode(record)
}

fn applied(transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
    let stream = event.envelope().stream();
    match stream.stream_type() {
        BankAccount::STREAM_TYPE => {
            accounts::apply(transaction, stream, &decoded(&AccountCodec, event)?)
        }
        Item::<TagKind>::STREAM_TYPE => {
            tags::apply(transaction, stream, &decoded(&TagCodec, event)?)
        }
        Entry::<ExpenseKind>::STREAM_TYPE => {
            let change = entry_change(&decoded(&ExpenseCodec, event)?);
            entries::apply(transaction, stream, change)
        }
        Entry::<IncomeKind>::STREAM_TYPE => {
            let change = entry_change(&decoded(&IncomeCodec, event)?);
            entries::apply(transaction, stream, change)
        }
        _ => Err("not a stream of a month".into()),
    }
}

impl ReadModel for MonthsReadModel {
    fn name(&self) -> &'static str {
        "reports.months"
    }

    fn revision(&self) -> u32 {
        1
    }

    fn event_types(&self) -> &'static [&'static str] {
        &TYPES
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        applied(transaction, event)
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        let mut emptied = TABLES.iter().map(|table| format!("DELETE FROM {table};"));
        let script: String = emptied.by_ref().collect();
        transaction.execute_batch(&script)?;
        Ok(())
    }
}

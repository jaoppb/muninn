//! A row of the read model back into the domain.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::money::{InstallmentCount, InstallmentPlan, Money};
use rusqlite::Row;

use super::method;
use crate::domain::{
    AccountId, Amount, CardId, CounterpartyId, Description, Entry, EntryDetails, EntryEvent,
    EntryId, EntryKey, EntryKind, EntryProfile, Note, PaidFrom, PaymentMethod, Posting, TagId,
    TagSet,
};

/// What [`profile`] reads, to follow with a `WHERE`.
pub(super) const SELECT: &str = "SELECT entry_id, owner_id, account_id, counterparty_id,
    minor_units, currency, date, note, voided_at, version,
    (SELECT group_concat(tag_id) FROM entries_entry_tags AS tags
        WHERE tags.kind = entries.kind AND tags.entry_id = entries.entry_id),
    kind, method, method_due_date, card_id, installments, installments_kept, installments_total
    FROM entries_entries AS entries";

/// A column that does not hold what the adapter wrote.
fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn uuid(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    let text: String = row.get(column)?;
    Uuid::parse_str(&text).map_err(|error| invalid(column, error))
}

fn posting(row: &Row<'_>) -> rusqlite::Result<Posting> {
    let currency = row.get::<_, String>(5)?.parse();
    let currency = currency.map_err(|error| invalid(5, error))?;
    let money = Money::new(row.get(4)?, currency);
    let amount = Amount::new(money).map_err(|error| invalid(4, error))?;
    let date = row.get::<_, String>(6)?.parse();
    let date = date.map_err(|error| invalid(6, error))?;
    let plan = plan(row, money)?;
    Ok(Posting::new(amount, date, source(row)?).in_installments(plan))
}

fn count(row: &Row<'_>, column: usize) -> rusqlite::Result<InstallmentCount> {
    InstallmentCount::new(row.get(column)?)
        .ok_or_else(|| invalid(column, "installments are from 1 to 24"))
}

fn plan(row: &Row<'_>, billed: Money) -> rusqlite::Result<InstallmentPlan> {
    let installments = count(row, 15)?;
    if row.get::<_, Option<u16>>(16)?.is_none() {
        return Ok(InstallmentPlan::over(installments));
    }
    let total = Money::new(row.get(17)?, billed.currency());
    let plan = InstallmentPlan::cancelled(installments, count(row, 16)?, total);
    plan.ok_or_else(|| invalid(16, "a cancellation leaves fewer installments"))
}

fn source(row: &Row<'_>) -> rusqlite::Result<PaidFrom> {
    let carded: Option<String> = row.get(14)?;
    Ok(if carded.is_some() {
        CardId::from(uuid(row, 14)?).into()
    } else {
        AccountId::from(uuid(row, 2)?).into()
    })
}

fn tags(row: &Row<'_>) -> rusqlite::Result<TagSet> {
    let joined: Option<String> = row.get(10)?;
    let ids = joined.iter().flat_map(|text| text.split(','));
    let ids: Result<Vec<_>, _> = ids.map(Uuid::parse_str).collect();
    let ids = ids.map_err(|error| invalid(10, error))?;
    TagSet::new(ids.into_iter().map(TagId::from)).map_err(|error| invalid(10, error))
}

fn method_of(row: &Row<'_>) -> rusqlite::Result<Option<PaymentMethod>> {
    let name: Option<String> = row.get(12)?;
    let due_date: Option<String> = row.get(13)?;
    let read = name.map(|name| method::read(&name, due_date.as_deref()));
    read.transpose().map_err(|error| invalid(12, error))
}

fn details<K: EntryKind>(row: &Row<'_>) -> rusqlite::Result<EntryDetails<K>> {
    let counterparty: CounterpartyId<K> = uuid(row, 3)?.into();
    let note: Option<String> = row.get(7)?;
    let note = note.map(|text| Note::parse(&text)).transpose();
    let note = note.map_err(|error| invalid(7, error))?.flatten();
    let description = Description::new(counterparty)
        .noted(note)
        .tagged(tags(row)?)
        .paid_with(method_of(row)?)
        .map_err(|error| invalid(12, error))?;
    Ok(EntryDetails::new(posting(row)?, description))
}

fn entry<K: EntryKind>(row: &Row<'_>) -> rusqlite::Result<Entry<K>> {
    let entry = Entry::new(details(row)?);
    if row.get::<_, Option<i64>>(8)?.is_none() {
        return Ok(entry);
    }
    let voided = entry.after(&EntryEvent::Voided);
    voided.map_err(|error| invalid(8, error))
}

/// The entry in a row of [`SELECT`].
pub(super) fn profile<K: EntryKind>(row: &Row<'_>) -> rusqlite::Result<EntryProfile<K>> {
    let key = EntryKey::new(UserId::from(uuid(row, 1)?), EntryId::from(uuid(row, 0)?));
    let version = u64::try_from(row.get::<_, i64>(9)?).map_err(|error| invalid(9, error))?;
    let version = version.try_into().map_err(|error| invalid(9, error))?;
    let since = row.get::<_, Option<i64>>(8)?.map(Instant::from_unix_millis);
    let found = EntryProfile::new(key, entry(row)?, StreamVersion::new(version));
    Ok(found.since(since))
}

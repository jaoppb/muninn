//! A row of the read model back into the domain.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::money::Money;
use rusqlite::Row;

use crate::domain::{
    Annotation, BankAccountId, Movement, Note, Route, TagId, TagSet, Transfer, TransferAmount,
    TransferDetails, TransferEvent, TransferId, TransferKey, TransferProfile,
};

/// What [`profile`] reads, to follow with a `WHERE`.
pub(super) const SELECT: &str = "SELECT transfer_id, owner_id, source_account_id,
    destination_account_id, minor_units, currency, date, note, voided_at, version,
    (SELECT group_concat(tag_id) FROM accounts_transfer_tags AS tags
        WHERE tags.transfer_id = transfers.transfer_id)
    FROM accounts_transfers AS transfers";

/// A column that does not hold what the adapter wrote.
fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn uuid(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    let text: String = row.get(column)?;
    Uuid::parse_str(&text).map_err(|error| invalid(column, error))
}

fn movement(row: &Row<'_>) -> rusqlite::Result<Movement> {
    let source = BankAccountId::from(uuid(row, 2)?);
    let route = Route::new(source, BankAccountId::from(uuid(row, 3)?));
    let route = route.map_err(|error| invalid(3, error))?;
    let currency = row.get::<_, String>(5)?.parse();
    let currency = currency.map_err(|error| invalid(5, error))?;
    let amount = TransferAmount::new(Money::new(row.get(4)?, currency));
    let amount = amount.map_err(|error| invalid(4, error))?;
    let date = row.get::<_, String>(6)?.parse();
    let date = date.map_err(|error| invalid(6, error))?;
    Ok(Movement::new(route, amount, date))
}

fn tags(row: &Row<'_>) -> rusqlite::Result<TagSet> {
    let joined: Option<String> = row.get(10)?;
    let ids = joined.iter().flat_map(|text| text.split(','));
    let ids: Result<Vec<_>, _> = ids.map(Uuid::parse_str).collect();
    let ids = ids.map_err(|error| invalid(10, error))?;
    TagSet::new(ids.into_iter().map(TagId::from)).map_err(|error| invalid(10, error))
}

fn transfer(row: &Row<'_>) -> rusqlite::Result<Transfer> {
    let note: Option<String> = row.get(7)?;
    let note = note.map(|text| Note::parse(&text)).transpose();
    let note = note.map_err(|error| invalid(7, error))?.flatten();
    let annotation = Annotation::new(note, tags(row)?);
    let transfer = Transfer::new(TransferDetails::new(movement(row)?, annotation));
    if row.get::<_, Option<i64>>(8)?.is_none() {
        return Ok(transfer);
    }
    let voided = transfer.after(&TransferEvent::Voided);
    voided.map_err(|error| invalid(8, error))
}

/// The transfer in a row of [`SELECT`].
pub(super) fn profile(row: &Row<'_>) -> rusqlite::Result<TransferProfile> {
    let owner = UserId::from(uuid(row, 1)?);
    let key = TransferKey::new(owner, TransferId::from(uuid(row, 0)?));
    let version = u64::try_from(row.get::<_, i64>(9)?).map_err(|error| invalid(9, error))?;
    let version = version.try_into().map_err(|error| invalid(9, error))?;
    let version = StreamVersion::new(version);
    let since = row.get::<_, Option<i64>>(8)?.map(Instant::from_unix_millis);
    Ok(TransferProfile::new(key, transfer(row)?, version).since(since))
}

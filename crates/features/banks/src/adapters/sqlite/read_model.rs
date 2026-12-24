//! `banks.banks`: one row per bank, which also keeps names unique per person.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::EVENT_TYPES;
use super::codec::BankCodec;
use crate::domain::{BankDetails, BankEvent, BankName, KnownBank};

/// The read model of banks.
#[derive(Debug, Clone, Copy, Default)]
pub struct BanksReadModel;

fn decoded(event: &StoredEvent) -> Result<BankEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the bank is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    BankCodec.decode(record)
}

fn version(stream: &StreamPosition) -> Result<i64, Cause> {
    Ok(i64::try_from(stream.version().get().get())?)
}

fn insert(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &BankDetails,
) -> Result<(), Cause> {
    let name = details.label().name();
    let key = name.key();
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        name.as_str(),
        key.as_str(),
        details.label().icon().map(Icon::key),
        details.known().map(KnownBank::key),
        version(stream)?,
        details.label().color().map(Color::key),
    ];
    let query = "INSERT INTO banks_banks
                 (bank_id, owner_id, name, name_key, icon, known_key, version, color)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)";
    transaction.execute(query, row)?;
    Ok(())
}

fn rename(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    name: &BankName,
) -> Result<(), Cause> {
    let key = name.key();
    let row = params![
        name.as_str(),
        key.as_str(),
        version(stream)?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE banks_banks SET name = ?1, name_key = ?2, version = ?3 WHERE bank_id = ?4";
    transaction.execute(query, row)?;
    Ok(())
}

fn set_archived(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    since: Option<Instant>,
) -> Result<(), Cause> {
    let row = params![
        since.map(Instant::unix_millis),
        version(stream)?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE banks_banks SET archived_at = ?1, version = ?2 WHERE bank_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn set_icon(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    icon: Option<Icon>,
) -> Result<(), Cause> {
    let row = params![
        icon.map(Icon::key),
        version(stream)?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE banks_banks SET icon = ?1, version = ?2 WHERE bank_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn set_color(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    color: Option<Color>,
) -> Result<(), Cause> {
    let row = params![
        color.map(Color::key),
        version(stream)?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE banks_banks SET color = ?1, version = ?2 WHERE bank_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

impl ReadModel for BanksReadModel {
    fn name(&self) -> &'static str {
        "banks.banks"
    }

    fn revision(&self) -> u32 {
        3
    }

    fn event_types(&self) -> &'static [&'static str] {
        &EVENT_TYPES
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let stream = event.envelope().stream();
        match decoded(event)? {
            BankEvent::Created(details) => insert(transaction, stream, &details),
            BankEvent::Renamed(name) => rename(transaction, stream, &name),
            BankEvent::Archived => {
                let at = event.envelope().context().occurred_at();
                set_archived(transaction, stream, Some(at))
            }
            BankEvent::Unarchived => set_archived(transaction, stream, None),
            BankEvent::IconChanged(icon) => set_icon(transaction, stream, icon),
            BankEvent::ColorChanged(color) => set_color(transaction, stream, color),
        }
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM banks_banks", [])?;
        Ok(())
    }
}

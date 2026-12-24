//! The name, icon and standing of each bank.

use muninn_banks::events::{BankDetails, BankEvent};
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_shared::store::events::StreamPosition;
use rusqlite::{ToSql, Transaction, params};

fn create(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &BankDetails,
) -> Result<(), Cause> {
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        details.label().name().as_str(),
        details.label().icon().map(Icon::key),
        details.label().color().map(Color::key),
    ];
    let query = "INSERT INTO reports_banks (bank_id, owner_id, name, archived, icon, color)
                 VALUES (?1, ?2, ?3, 0, ?4, ?5)";
    transaction.execute(query, row)?;
    Ok(())
}

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    event: &BankEvent,
) -> Result<(), Cause> {
    let bank = stream.stream_id().to_string();
    let (column, value): (&str, Box<dyn ToSql>) = match event {
        BankEvent::Created(details) => return create(transaction, stream, details),
        BankEvent::Renamed(name) => ("name", Box::new(name.as_str().to_owned())),
        BankEvent::IconChanged(icon) => ("icon", Box::new(icon.map(Icon::key))),
        BankEvent::ColorChanged(color) => ("color", Box::new(color.map(Color::key))),
        BankEvent::Archived => ("archived", Box::new(true)),
        BankEvent::Unarchived => ("archived", Box::new(false)),
    };
    let query = format!("UPDATE reports_banks SET {column} = ?2 WHERE bank_id = ?1");
    transaction.execute(&query, params![bank, value])?;
    Ok(())
}

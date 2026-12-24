//! The account rows.

use muninn_accounts::events::{AccountDetails, AccountEvent};
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_shared::store::events::StreamPosition;
use rusqlite::{Transaction, params};

use super::dated::Dated;
use crate::adapters::changes::opening;
use crate::domain::Opening;

fn insert(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &AccountDetails,
) -> rusqlite::Result<usize> {
    let held = opening(details.opening());
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        details.name().as_str(),
        held.balance().minor_units(),
        held.balance().currency().code(),
        held.date().to_string(),
        details.icon().map(Icon::key),
        details.color().map(Color::key),
    ];
    let query = "INSERT INTO reports_accounts (account_id, owner_id, name, opening_minor_units,
                 currency, opening_date, icon, color)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)";
    transaction.execute(query, row)
}

fn correct(
    transaction: &Transaction<'_>,
    account_id: &str,
    held: Opening,
) -> rusqlite::Result<usize> {
    let row = params![
        held.balance().minor_units(),
        held.date().to_string(),
        account_id,
    ];
    let query = "UPDATE reports_accounts SET opening_minor_units = ?1, opening_date = ?2
                 WHERE account_id = ?3";
    transaction.execute(query, row)
}

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    dated: &Dated<AccountEvent>,
) -> Result<(), Cause> {
    let account_id = stream.stream_id().to_string();
    match dated.event() {
        AccountEvent::Opened(details) => insert(transaction, stream, details),
        AccountEvent::Renamed(name) => transaction.execute(
            "UPDATE reports_accounts SET name = ?1 WHERE account_id = ?2",
            [name.as_str(), &account_id],
        ),
        AccountEvent::OpeningCorrected(found) => correct(transaction, &account_id, opening(*found)),
        AccountEvent::IconChanged(icon) => transaction.execute(
            "UPDATE reports_accounts SET icon = ?1 WHERE account_id = ?2",
            params![icon.map(Icon::key), account_id],
        ),
        AccountEvent::ColorChanged(color) => transaction.execute(
            "UPDATE reports_accounts SET color = ?1 WHERE account_id = ?2",
            params![color.map(Color::key), account_id],
        ),
        AccountEvent::Archived => transaction.execute(
            "UPDATE reports_accounts SET archived_at = ?1 WHERE account_id = ?2",
            params![dated.happened().unix_millis(), account_id],
        ),
    }?;
    Ok(())
}

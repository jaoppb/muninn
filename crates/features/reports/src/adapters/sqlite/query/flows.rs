//! The entries of a month one by one, and its transfers.

use muninn_core::money::Money;
use rusqlite::{Connection, Row, params};

use super::accounts::{currency, invalid, uuid};
use super::shares::tags_of;
use crate::adapters::sqlite::methods::method_of;
use crate::application::MonthQuery;
use crate::domain::{
    AccountId, CardId, Charge, Entries, Expense, Moved, Movement, Route, Share, TransferId,
};

/// What an expense row says, whoever paid it.
struct Spent {
    entry_id: String,
    amount: Money,
}

fn spent(row: &Row<'_>) -> rusqlite::Result<Spent> {
    let signed = Money::new(row.get(1)?, currency(row, 2)?);
    let amount = signed.checked_neg().map_err(|error| invalid(1, error))?;
    Ok(Spent {
        entry_id: row.get(0)?,
        amount,
    })
}

const OF_ACCOUNTS: &str = "SELECT entry_id, signed_minor_units, currency, method
     FROM reports_entries
     WHERE owner_id = ?1 AND kind = 'entries.expense' AND voided = 0 AND account_id IS NOT NULL
         AND date >= ?2 || '-01' AND date <= ?2 || '-31'";

/// A purchase counts less what was refunded of it, and not at all once nothing is left.
const ON_CARDS: &str = "SELECT entry_id, net, currency, card_id
     FROM (SELECT *, signed_minor_units + (SELECT COALESCE(SUM(minor_units), 0)
             FROM reports_refunds AS refunds WHERE refunds.entry_id = entries.entry_id) AS net
         FROM reports_entries AS entries)
     WHERE owner_id = ?1 AND voided = 0 AND card_id IS NOT NULL AND net <> 0
         AND date >= ?2 || '-01' AND date <= ?2 || '-31'";

fn expense(connection: &Connection, row: &Row<'_>) -> rusqlite::Result<Expense> {
    let found = spent(row)?;
    let method: Option<String> = row.get(3)?;
    let tags = tags_of(connection, &found.entry_id)?;
    let share = Share::new(tags, found.amount);
    Ok(Expense::new(method_of(method.as_deref()), share))
}

fn charge(connection: &Connection, row: &Row<'_>) -> rusqlite::Result<Charge> {
    let found = spent(row)?;
    let card = CardId::from(uuid(row, 3)?);
    let tags = tags_of(connection, &found.entry_id)?;
    Ok(Charge::new(card, Share::new(tags, found.amount)))
}

fn expenses(connection: &Connection, query: MonthQuery) -> rusqlite::Result<Vec<Expense>> {
    let mut statement = connection.prepare(OF_ACCOUNTS)?;
    let row = params![query.owner().to_string(), query.month().to_string()];
    let found = statement.query_map(row, |row| expense(connection, row))?;
    found.collect()
}

fn charges(connection: &Connection, query: MonthQuery) -> rusqlite::Result<Vec<Charge>> {
    let mut statement = connection.prepare(ON_CARDS)?;
    let row = params![query.owner().to_string(), query.month().to_string()];
    let found = statement.query_map(row, |row| charge(connection, row))?;
    found.collect()
}

const MOVED: &str = "SELECT transfer_id, date, minor_units, currency, source_account_id,
         destination_account_id
     FROM reports_transfers
     WHERE owner_id = ?1 AND voided = 0 AND date >= ?2 || '-01' AND date <= ?2 || '-31'";

fn moved(row: &Row<'_>) -> rusqlite::Result<Moved> {
    let date: String = row.get(1)?;
    let date = date.parse().map_err(|error| invalid(1, error))?;
    let amount = Money::new(row.get(2)?, currency(row, 3)?);
    let source = AccountId::from(uuid(row, 4)?);
    let route = Route::new(source, AccountId::from(uuid(row, 5)?));
    let transfer = TransferId::from(uuid(row, 0)?);
    Ok(Moved::new(transfer, Movement::new(date, amount), route))
}

fn transfers(connection: &Connection, query: MonthQuery) -> rusqlite::Result<Vec<Moved>> {
    let mut statement = connection.prepare(MOVED)?;
    let row = params![query.owner().to_string(), query.month().to_string()];
    let found = statement.query_map(row, moved)?;
    found.collect()
}

pub(super) fn of_month(connection: &Connection, query: MonthQuery) -> rusqlite::Result<Entries> {
    Ok(Entries::new(
        expenses(connection, query)?,
        charges(connection, query)?,
        transfers(connection, query)?,
    ))
}

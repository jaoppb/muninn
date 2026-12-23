//! What was charged on cards in a month.

use muninn_core::money::Money;
use rusqlite::{Connection, params};

use super::accounts::{currency, invalid};
use crate::application::MonthQuery;
use crate::domain::CardTotals;

pub(super) fn of_month(connection: &Connection, query: MonthQuery) -> rusqlite::Result<CardTotals> {
    let sql = "SELECT currency, expenses FROM reports_card_totals
               WHERE owner_id = ?1 AND month = ?2";
    let mut statement = connection.prepare(sql)?;
    let row = params![query.owner().to_string(), query.month().to_string()];
    let found = statement.query_map(row, |row| {
        let spent = Money::new(row.get(1)?, currency(row, 0)?);
        spent.checked_neg().map_err(|error| invalid(1, error))
    })?;
    let mut totals = CardTotals::default();
    for spent in found {
        totals.add(spent?).map_err(|error| invalid(1, error))?;
    }
    Ok(totals)
}

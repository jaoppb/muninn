//! The refunds of the card purchases.

use muninn_cards::events::{RefundRef, Refunding};
use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::{Currency, InstallmentRefund, Money};
use rusqlite::{Connection, Row, params};

use crate::adapters::changes::RefundChange;

const PUT: &str = "INSERT INTO reports_refunds (refund_id, entry_id, minor_units, currency, date,
         posted_on, rule)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
     ON CONFLICT (refund_id) DO UPDATE SET minor_units = ?3, currency = ?4, date = ?5,
         posted_on = ?6, rule = ?7";

fn put(connection: &Connection, entry_id: &str, refunding: &Refunding) -> Result<(), Cause> {
    let money = refunding.amount();
    let row = params![
        refunding.refund().to_string(),
        entry_id,
        money.minor_units(),
        money.currency().code(),
        refunding.date().to_string(),
        refunding.posted().to_string(),
        refunding.rule().code(),
    ];
    connection.execute(PUT, row)?;
    Ok(())
}

/// Notes what a refund event did to the purchase `entry_id`.
pub(super) fn note(
    connection: &Connection,
    entry_id: &str,
    change: RefundChange,
) -> Result<(), Cause> {
    match change {
        RefundChange::Put(refunding) => put(connection, entry_id, &refunding),
        RefundChange::Void(refund) => {
            let query = "DELETE FROM reports_refunds WHERE refund_id = ?1";
            connection.execute(query, [refund.to_string()])?;
            Ok(())
        }
    }
}

fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn parsed<T: std::str::FromStr>(row: &Row<'_>, column: usize) -> rusqlite::Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let text: String = row.get(column)?;
    text.parse().map_err(|error| invalid(column, error))
}

fn refunding(row: &Row<'_>) -> rusqlite::Result<Refunding> {
    let refund = RefundRef::from(parsed::<Uuid>(row, 0)?);
    let amount = Money::new(row.get(1)?, parsed::<Currency>(row, 2)?);
    let rule = InstallmentRefund::parse(&row.get::<_, String>(5)?);
    let rule = rule.ok_or_else(|| invalid(5, "unknown installment refund"))?;
    let found = Refunding::new(refund, parsed(row, 3)?, amount);
    Ok(found.posted_on(parsed(row, 4)?).ruled_by(rule))
}

/// The refunds that count of the purchase `entry_id`.
pub(super) fn of_entry(
    connection: &Connection,
    entry_id: &str,
) -> rusqlite::Result<Vec<Refunding>> {
    let query = "SELECT refund_id, minor_units, currency, date, posted_on, rule
                 FROM reports_refunds WHERE entry_id = ?1 ORDER BY refund_id";
    let mut statement = connection.prepare(query)?;
    let found = statement.query_map([entry_id], refunding)?;
    found.collect()
}

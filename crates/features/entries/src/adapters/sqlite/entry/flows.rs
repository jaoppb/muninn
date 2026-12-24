//! [`AccountFlows`] over the read model, across every kind.

use muninn_core::money::Money;
use muninn_shared::store::Store;
use rusqlite::{Connection, params};

use super::row::{SELECT, profile};
use crate::adapters::sqlite::port_error;
use crate::application::{AccountFlows, CardCharges, CardQuery, FlowQuery, PortError};
use crate::domain::{EntryProfile, ExpenseKind};

/// The sums of the entries in the database.
#[derive(Debug, Clone)]
pub struct SqliteFlows(Store);

impl SqliteFlows {
    /// Over `store`, which must have the slice's migrations.
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self(store)
    }
}

const SUM: &str = "SELECT COALESCE(SUM(CASE kind WHEN 'income' THEN minor_units
        ELSE -minor_units END), 0)
    FROM entries_entries
    WHERE owner_id = ?1 AND account_id = ?2 AND date >= ?3 AND currency = ?4 AND voided = 0";

fn sum(connection: &Connection, query: FlowQuery) -> rusqlite::Result<i64> {
    let row = params![
        query.owner().to_string(),
        query.account().to_string(),
        query.from().to_string(),
        query.currency().code(),
    ];
    connection.query_row(SUM, row, |found| found.get(0))
}

impl AccountFlows for SqliteFlows {
    async fn net(&self, query: FlowQuery) -> Result<Money, PortError> {
        let summed = self.0.call(move |connection| sum(connection, query));
        let minor_units = summed.await.map_err(port_error)?;
        Ok(Money::new(minor_units, query.currency()))
    }
}

/// The sums of what was charged on cards.
#[derive(Debug, Clone)]
pub struct SqliteCardCharges(Store);

impl SqliteCardCharges {
    /// Over `store`, which must have the slice's migrations.
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self(store)
    }
}

const CHARGED: &str = "SELECT COALESCE(SUM(minor_units), 0) FROM entries_entries
    WHERE owner_id = ?1 AND card_id = ?2 AND currency = ?3 AND voided = 0";

fn charged(connection: &Connection, query: CardQuery) -> rusqlite::Result<i64> {
    let row = params![
        query.owner().to_string(),
        query.card().to_string(),
        query.currency().code(),
    ];
    connection.query_row(CHARGED, row, |found| found.get(0))
}

fn bought(
    connection: &Connection,
    query: CardQuery,
) -> rusqlite::Result<Vec<EntryProfile<ExpenseKind>>> {
    let asked = format!(
        "{SELECT} WHERE owner_id = ?1 AND card_id = ?2 AND currency = ?3 AND voided = 0
         ORDER BY date DESC, entry_id DESC"
    );
    let row = params![
        query.owner().to_string(),
        query.card().to_string(),
        query.currency().code(),
    ];
    let mut statement = connection.prepare(&asked)?;
    let found = statement.query_map(row, profile)?;
    found.collect()
}

impl CardCharges for SqliteCardCharges {
    async fn purchases(
        &self,
        query: CardQuery,
    ) -> Result<Vec<EntryProfile<ExpenseKind>>, PortError> {
        let found = self.0.call(move |connection| bought(connection, query));
        found.await.map_err(port_error)
    }

    async fn charged(&self, query: CardQuery) -> Result<Money, PortError> {
        let summed = self.0.call(move |connection| charged(connection, query));
        let minor_units = summed.await.map_err(port_error)?;
        Ok(Money::new(minor_units, query.currency()))
    }
}

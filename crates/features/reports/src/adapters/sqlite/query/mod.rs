//! [`MonthViews`] over the tables. Every statement filters by the owner.

mod accounts;
mod cards;
mod due;
mod tags;

use rusqlite::Connection;

use super::{SqliteMonths, port_error};
use crate::application::{MonthQuery, MonthViews, PortError};
use crate::domain::MonthFacts;

fn facts(connection: &Connection, query: MonthQuery) -> rusqlite::Result<MonthFacts> {
    let facts = MonthFacts::new(
        accounts::of_month(connection, query)?,
        tags::of_month(connection, query)?,
        tags::overlaps(connection, query)?,
    );
    let facts = facts.with_cards(cards::of_month(connection, query)?);
    Ok(facts.with_due(due::of_month(connection, query)?))
}

impl MonthViews for SqliteMonths {
    async fn facts(&self, query: MonthQuery) -> Result<MonthFacts, PortError> {
        // One job holds the connection, so no append falls between the statements.
        let read = self.0.call(move |connection| facts(connection, query));
        read.await.map_err(port_error)
    }
}

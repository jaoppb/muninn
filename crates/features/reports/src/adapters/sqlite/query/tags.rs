//! The tags of a month and where they overlap.

use muninn_core::money::Money;
use rusqlite::{Connection, Row, params};

use super::accounts::{currency, label, uuid};
use crate::application::MonthQuery;
use crate::domain::{Overlaps, Tag, TagFacts, TagId, Totals};

/// The empty tag id holds the untagged entries, which have no row in `reports_tags`.
const TAGS: &str = "SELECT totals.tag_id, totals.currency, totals.income, totals.expenses,
        tags.name, tags.archived_at, tags.icon, tags.color
    FROM reports_tag_totals AS totals
    LEFT JOIN reports_tags AS tags
        ON tags.tag_id = totals.tag_id AND tags.owner_id = totals.owner_id
    WHERE totals.owner_id = ?1 AND totals.month = ?2
        AND (totals.tag_id = '' OR tags.tag_id IS NOT NULL)";

fn facts(row: &Row<'_>) -> rusqlite::Result<TagFacts> {
    let held = currency(row, 1)?;
    let income = Money::new(row.get(2)?, held);
    let totals = Totals::new(income, Money::new(row.get(3)?, held));
    if row.get::<_, String>(0)?.is_empty() {
        return Ok(TagFacts::new(None, totals));
    }
    let tag = Tag::new(TagId::from(uuid(row, 0)?), label(row, 4)?);
    Ok(TagFacts::new(Some(tag), totals))
}

pub(super) fn of_month(
    connection: &Connection,
    query: MonthQuery,
) -> rusqlite::Result<Vec<TagFacts>> {
    let mut statement = connection.prepare(TAGS)?;
    let row = params![query.owner().to_string(), query.month().to_string()];
    let found = statement.query_map(row, facts)?;
    found.collect()
}

pub(super) fn overlaps(connection: &Connection, query: MonthQuery) -> rusqlite::Result<Overlaps> {
    let sql = "SELECT currency FROM reports_overlaps WHERE owner_id = ?1 AND month = ?2";
    let mut statement = connection.prepare(sql)?;
    let row = params![query.owner().to_string(), query.month().to_string()];
    let found = statement.query_map(row, |row| currency(row, 0))?;
    found.collect()
}

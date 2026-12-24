//! The card installments due in a month, computed from the purchases and each card's days.

use std::collections::HashMap;

use muninn_cards::events::{Cycle, CycleChange, DayOfMonth};
use muninn_core::money::{InstallmentCount, InstallmentPlan, Money};
use rusqlite::{Connection, Row, params};

use super::accounts::{currency, invalid, label, uuid};
use super::sheets::named_cards;
use crate::adapters::changes::{Carded, Holder, Posted};
use crate::adapters::due::CardDays;
use crate::adapters::sqlite::refunds;
use crate::application::MonthQuery;
use crate::domain::{Card, CardId, DueCharge, Tag, TagId};

const PURCHASES: &str = "SELECT kind, entry_id, card_id, signed_minor_units, currency, date,
        installments, installments_kept, installments_total
    FROM reports_entries
    WHERE owner_id = ?1 AND card_id IS NOT NULL AND voided = 0 AND date <= ?2 || '-31'";

const TAGS: &str = "SELECT tags.tag_id, tags.name, tags.archived_at, tags.icon, tags.color
    FROM reports_entry_tags AS tagged
    JOIN reports_tags AS tags ON tags.tag_id = tagged.tag_id AND tags.owner_id = ?1
    WHERE tagged.kind = ?2 AND tagged.entry_id = ?3";

const CYCLES: &str = "SELECT card_id, changed_on, closing_day, due_day FROM reports_card_cycles
    WHERE owner_id = ?1 ORDER BY card_id, version";

const DUE_DATES: &str =
    "SELECT card_id, closing, due FROM reports_card_due_dates WHERE owner_id = ?1";

type Days = HashMap<CardId, CardDays>;

/// A purchase, and the name and days of every card.
struct Known<'read> {
    cards: &'read [Card],
    days: &'read Days,
    found: &'read Purchase,
}

/// A card purchase and which entry it is.
struct Purchase {
    key: [String; 2],
    card: CardId,
    posted: Posted,
}

fn parsed<T: std::str::FromStr>(row: &Row<'_>, column: usize) -> rusqlite::Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let text: String = row.get(column)?;
    text.parse().map_err(|error| invalid(column, error))
}

fn count(row: &Row<'_>, column: usize) -> rusqlite::Result<InstallmentCount> {
    InstallmentCount::new(row.get(column)?)
        .ok_or_else(|| invalid(column, "installments are from 1 to 24"))
}

pub(super) fn plan(row: &Row<'_>, billed: Money) -> rusqlite::Result<InstallmentPlan> {
    let installments = count(row, 6)?;
    if row.get::<_, Option<u16>>(7)?.is_none() {
        return Ok(InstallmentPlan::over(installments));
    }
    let total = Money::new(row.get(8)?, billed.currency());
    let plan = InstallmentPlan::cancelled(installments, count(row, 7)?, total);
    plan.ok_or_else(|| invalid(7, "a cancellation leaves fewer installments"))
}

fn purchase(row: &Row<'_>) -> rusqlite::Result<Purchase> {
    let card = CardId::from(uuid(row, 2)?);
    let signed = Money::new(row.get(3)?, currency(row, 4)?);
    let billed = signed.checked_neg().map_err(|error| invalid(3, error))?;
    let plan = plan(row, billed)?;
    let holder = Holder::Card(Carded::new(card, plan));
    Ok(Purchase {
        key: [row.get(0)?, row.get(1)?],
        card,
        posted: Posted::new(holder, signed, parsed(row, 5)?),
    })
}

fn change(row: &Row<'_>) -> rusqlite::Result<CycleChange> {
    let day = |column| {
        let found = DayOfMonth::new(row.get(column)?);
        found.map_err(|error| invalid(column, error))
    };
    let cycle = Cycle::new(day(2)?, day(3)?);
    Ok(CycleChange::new(parsed(row, 1)?, cycle))
}

fn days(connection: &Connection, owner: &str) -> rusqlite::Result<Days> {
    let mut days = Days::new();
    let mut statement = connection.prepare(CYCLES)?;
    let mut rows = statement.query([owner])?;
    while let Some(row) = rows.next()? {
        let card = CardId::from(uuid(row, 0)?);
        days.entry(card).or_default().change(change(row)?);
    }
    let mut statement = connection.prepare(DUE_DATES)?;
    let mut rows = statement.query([owner])?;
    while let Some(row) = rows.next()? {
        let card = days.entry(CardId::from(uuid(row, 0)?)).or_default();
        card.set_due(parsed(row, 1)?, parsed(row, 2)?);
    }
    Ok(days)
}

fn tags(connection: &Connection, owner: &str, key: &[String; 2]) -> rusqlite::Result<Vec<Tag>> {
    let mut statement = connection.prepare(TAGS)?;
    let [kind, entry_id] = key;
    let found = statement.query_map([owner, kind, entry_id], |row| {
        Ok(Tag::new(TagId::from(uuid(row, 0)?), label(row, 1)?))
    })?;
    found.collect()
}

fn purchases(connection: &Connection, query: MonthQuery) -> rusqlite::Result<Vec<Purchase>> {
    let mut statement = connection.prepare(PURCHASES)?;
    let row = params![query.owner().to_string(), query.month().to_string()];
    let found = statement.query_map(row, purchase)?;
    let found = found.map(|found| refunded(connection, found?));
    found.collect()
}

/// The purchase with its refunds.
fn refunded(connection: &Connection, mut found: Purchase) -> rusqlite::Result<Purchase> {
    let refunds = refunds::of_entry(connection, &found.key[1])?;
    found.posted = found.posted.refunded(refunds);
    Ok(found)
}

/// The installments of one purchase due in the month.
fn due_of(
    connection: &Connection,
    query: MonthQuery,
    Known { cards, days, found }: Known<'_>,
) -> rusqlite::Result<Vec<DueCharge>> {
    let named = cards.iter().find(|card| card.card_id() == found.card);
    let Some((named, held)) = named.zip(days.get(&found.card)) else {
        return Ok(Vec::new());
    };
    let parts = held.due_in(&found.posted, query.month());
    let parts = parts.map_err(|error| invalid(0, error))?;
    let tags = tags(connection, &query.owner().to_string(), &found.key)?;
    let charge = |part| DueCharge::new(named.clone(), part, tags.clone());
    Ok(parts.into_iter().map(charge).collect())
}

pub(super) fn of_month(
    connection: &Connection,
    query: MonthQuery,
) -> rusqlite::Result<Vec<DueCharge>> {
    let days = days(connection, &query.owner().to_string())?;
    let cards = named_cards(connection, query)?;
    let mut charges = Vec::new();
    for found in purchases(connection, query)? {
        let known = Known {
            cards: &cards,
            days: &days,
            found: &found,
        };
        charges.extend(due_of(connection, query, known)?);
    }
    Ok(charges)
}

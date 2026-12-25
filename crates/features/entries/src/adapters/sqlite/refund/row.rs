//! The refunds in the read model, back into the domain.

use std::collections::HashMap;

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::money::{InstallmentRefund, Money};
use rusqlite::{Connection, Row, params};

use crate::application::{CardQuery, Purchases, RefundStream, VoidTimes};
use crate::domain::{
    Amount, CardId, EntryId, EntryKey, Note, Refund, RefundDetails, RefundEvent, RefundId,
    RefundTerms, Refunds, Registration,
};

const SELECT: &str = "SELECT refund_id, card_id, minor_units, currency, date, posted_on, rule,
    note, voided_at, version, expense_id FROM entries_refunds";

/// A column that does not hold what the adapter wrote.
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

fn details(row: &Row<'_>) -> rusqlite::Result<RefundDetails> {
    let money = Money::new(row.get(2)?, parsed(row, 3)?);
    let amount = Amount::new(money).map_err(|error| invalid(2, error))?;
    let rule = InstallmentRefund::parse(&row.get::<_, String>(6)?);
    let rule = rule.ok_or_else(|| invalid(6, "unknown installment refund"))?;
    let note: Option<String> = row.get(7)?;
    let note = note.map(|text| Note::parse(&text)).transpose();
    let note = note.map_err(|error| invalid(7, error))?.flatten();
    let terms = RefundTerms::new(rule, note);
    let details = RefundDetails::new(amount, parsed(row, 4)?, terms);
    Ok(details.posted_on(parsed(row, 5)?))
}

/// Which refund was voided, and when.
#[derive(Clone, Copy)]
struct Voiding {
    refund: RefundId,
    since: Instant,
}

/// A row: its purchase, the events that give its refund and the version of the stream.
struct Stored {
    expense: EntryId,
    events: Vec<RefundEvent>,
    voided: Option<Voiding>,
    version: StreamVersion,
}

fn stored(row: &Row<'_>) -> rusqlite::Result<Stored> {
    let refund = RefundId::from(parsed::<Uuid>(row, 0)?);
    let card = CardId::from(parsed::<Uuid>(row, 1)?);
    let registration = Registration::new(refund, card, details(row)?);
    let mut events = vec![RefundEvent::Registered(registration)];
    let since = row.get::<_, Option<i64>>(8)?.map(Instant::from_unix_millis);
    events.extend(since.map(|_| RefundEvent::Voided(refund)));
    let version = u64::try_from(row.get::<_, i64>(9)?).map_err(|error| invalid(9, error))?;
    let version = version.try_into().map_err(|error| invalid(9, error))?;
    Ok(Stored {
        expense: EntryId::from(parsed::<Uuid>(row, 10)?),
        events,
        voided: since.map(|since| Voiding { refund, since }),
        version: StreamVersion::new(version),
    })
}

fn folded(events: &[RefundEvent]) -> rusqlite::Result<Refunds> {
    let folded = events.iter().try_fold(Refunds::default(), Refunds::after);
    folded.map_err(|error| invalid(0, error))
}

fn selected(
    connection: &Connection,
    filter: &str,
    row: &[String; 2],
) -> rusqlite::Result<Vec<Stored>> {
    let query = format!("{SELECT} WHERE owner_id = ?1 AND {filter} = ?2 ORDER BY refund_id");
    let mut statement = connection.prepare(&query)?;
    let found = statement.query_map(params![row[0], row[1]], stored)?;
    found.collect()
}

/// The refunds of a purchase and the version of their stream.
pub(in crate::adapters::sqlite) fn of_purchase(
    connection: &Connection,
    purchase: EntryKey,
) -> rusqlite::Result<RefundStream> {
    let row = [
        purchase.owner().to_string(),
        purchase.entry_id().to_string(),
    ];
    let found = selected(connection, "expense_id", &row)?;
    let version = found.first().map(|stored| stored.version);
    let mut voided = VoidTimes::default();
    for voiding in found.iter().filter_map(|stored| stored.voided) {
        voided.record(voiding.refund, voiding.since);
    }
    let events: Vec<_> = found.into_iter().flat_map(|stored| stored.events).collect();
    Ok(RefundStream::new(folded(&events)?, version).voided_at(voided))
}

/// The refunds that count on the purchases of a card, by purchase.
pub(in crate::adapters::sqlite) fn of_card(
    connection: &Connection,
    query: CardQuery,
) -> rusqlite::Result<HashMap<EntryId, Vec<Refund>>> {
    let row = [query.owner().to_string(), query.card().to_string()];
    let mut by_purchase: HashMap<EntryId, Vec<Refund>> = HashMap::new();
    for stored in selected(connection, "card_id", &row)? {
        let refunds = folded(&stored.events)?;
        let counting = refunds.active().cloned();
        by_purchase
            .entry(stored.expense)
            .or_default()
            .extend(counting);
    }
    Ok(by_purchase)
}

/// The rows of the refunds of some purchases of one person, in one query.
fn selected_of(connection: &Connection, purchases: &Purchases) -> rusqlite::Result<Vec<Stored>> {
    let asked = purchases.ids().iter();
    let asked = asked.map(|purchase| serde_json::Value::from(purchase.to_string()));
    let query = format!(
        "{SELECT} WHERE owner_id = ?1 AND expense_id IN (SELECT value FROM json_each(?2))
         ORDER BY refund_id"
    );
    let row = params![
        purchases.owner().to_string(),
        serde_json::Value::from(asked.collect::<Vec<_>>()).to_string(),
    ];
    let mut statement = connection.prepare(&query)?;
    let found = statement.query_map(row, stored)?;
    found.collect()
}

/// The refunds of some purchases of one person, by purchase.
pub(in crate::adapters::sqlite) fn of_purchases(
    connection: &Connection,
    purchases: &Purchases,
) -> rusqlite::Result<HashMap<EntryId, Refunds>> {
    let mut events: HashMap<EntryId, Vec<RefundEvent>> = HashMap::new();
    for row in selected_of(connection, purchases)? {
        events.entry(row.expense).or_default().extend(row.events);
    }
    let every = events.into_iter();
    every
        .map(|(purchase, events)| Ok((purchase, folded(&events)?)))
        .collect()
}

/// The purchase the refund is of, and whose it is.
pub(super) fn purchase_of(
    connection: &Connection,
    refund: RefundId,
) -> rusqlite::Result<Option<EntryKey>> {
    let query = "SELECT owner_id, expense_id FROM entries_refunds WHERE refund_id = ?1";
    let mut statement = connection.prepare(query)?;
    let mut found = statement.query_map([refund.to_string()], |row| {
        let owner = UserId::from(parsed::<Uuid>(row, 0)?);
        Ok(EntryKey::new(owner, EntryId::from(parsed::<Uuid>(row, 1)?)))
    })?;
    found.next().transpose()
}

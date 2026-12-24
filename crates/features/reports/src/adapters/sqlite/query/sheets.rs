//! The statements of every card of a person, and every tag.

use muninn_cards::events::{
    Billable, Carry, Cycle, CycleChange, DayOfMonth, DueDate, Funding, LedgerEvent,
    PayingAccountId, Payment, PaymentId, PaymentKey, Settlement,
};
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Currency, Money};
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use super::accounts::{currency, invalid, label, uuid};
use super::due::plan;
use super::shares::tags_of;
use crate::adapters::sqlite::refunds;
use crate::adapters::statements::{Purchased, Recorded, of_card};
use crate::application::MonthQuery;
use crate::domain::{Bank, BankId, Card, CardId, CardStatements, Issued, Tag, TagId};

fn date(row: &Row<'_>, column: usize) -> rusqlite::Result<CalendarDate> {
    let text: String = row.get(column)?;
    text.parse().map_err(|error| invalid(column, error))
}

fn day(row: &Row<'_>, column: usize) -> rusqlite::Result<DayOfMonth> {
    DayOfMonth::new(row.get(column)?).map_err(|error| invalid(column, error))
}

fn cycle(row: &Row<'_>) -> rusqlite::Result<CycleChange> {
    let cycle = Cycle::new(day(row, 1)?, day(row, 2)?);
    Ok(CycleChange::new(date(row, 0)?, cycle))
}

fn cycles(connection: &Connection, card_id: &str) -> rusqlite::Result<Vec<CycleChange>> {
    let query = "SELECT changed_on, closing_day, due_day FROM reports_card_cycles
                 WHERE card_id = ?1 ORDER BY version";
    let mut statement = connection.prepare(query)?;
    let found = statement.query_map([card_id], cycle)?;
    found.collect()
}

fn carry(row: &Row<'_>, held: Currency) -> rusqlite::Result<Option<Carry>> {
    let covered: Option<i64> = row.get(5)?;
    let line: Option<i64> = row.get(6)?;
    let both = covered.zip(line);
    Ok(both.map(|(covered, line)| Carry::new(Money::new(covered, held), Money::new(line, held))))
}

fn payment(row: &Row<'_>) -> rusqlite::Result<LedgerEvent> {
    let held = currency(row, 4)?;
    let key = PaymentKey::new(PaymentId::from(uuid(row, 0)?), date(row, 1)?);
    let funding = Funding::new(PayingAccountId::from(uuid(row, 2)?), date(row, 7)?);
    // The row holds what left the account, below zero.
    let moved = Money::new(row.get(3)?, held);
    let amount = moved.checked_neg().map_err(|error| invalid(3, error))?;
    let settlement = Settlement::new(amount, carry(row, held)?);
    let paid = Payment::new(key, funding, settlement);
    Ok(LedgerEvent::PaymentRecorded(paid))
}

const PAYMENTS: &str = "SELECT payment_id, closing, account_id, minor_units, currency,
         covered_minor_units, line_minor_units, date
     FROM reports_card_payments WHERE owner_id = ?1 AND card_id = ?2 AND voided = 0
     ORDER BY date, payment_id";

fn due(row: &Row<'_>) -> rusqlite::Result<LedgerEvent> {
    let change = DueDate::new(date(row, 0)?, date(row, 1)?);
    Ok(LedgerEvent::DueDateChanged(change))
}

fn events(
    connection: &Connection,
    owner: &str,
    card_id: &str,
) -> rusqlite::Result<Vec<LedgerEvent>> {
    let mut statement = connection.prepare(PAYMENTS)?;
    let paid = statement.query_map([owner, card_id], payment)?;
    let mut events = paid.collect::<rusqlite::Result<Vec<_>>>()?;
    let query = "SELECT closing, due FROM reports_card_due_dates
                 WHERE owner_id = ?1 AND card_id = ?2";
    let mut statement = connection.prepare(query)?;
    for found in statement.query_map([owner, card_id], due)? {
        events.push(found?);
    }
    Ok(events)
}

fn purchase(connection: &Connection, row: &Row<'_>) -> rusqlite::Result<Purchased> {
    let signed = Money::new(row.get(3)?, currency(row, 4)?);
    let billed = signed.checked_neg().map_err(|error| invalid(3, error))?;
    let entry_id: String = row.get(1)?;
    let tags = tags_of(connection, &entry_id)?;
    let billable = Billable::new(date(row, 5)?, billed).in_installments(plan(row, billed)?);
    let billable = billable.refunded(refunds::of_entry(connection, &entry_id)?);
    Ok(Purchased::new(tags, billable))
}

/// The columns [`plan`] reads are at the places the due query has them.
const PURCHASES: &str = "SELECT kind, entry_id, card_id, signed_minor_units, currency, date,
         installments, installments_kept, installments_total
     FROM reports_entries WHERE owner_id = ?1 AND card_id = ?2 AND voided = 0";

fn purchases(
    connection: &Connection,
    owner: &str,
    card_id: &str,
) -> rusqlite::Result<Vec<Purchased>> {
    let mut statement = connection.prepare(PURCHASES)?;
    let found = statement.query_map([owner, card_id], |row| purchase(connection, row))?;
    found.collect()
}

fn card(row: &Row<'_>) -> rusqlite::Result<Card> {
    let card_id = CardId::from(uuid(row, 0)?);
    let bank = Bank::new(BankId::from(uuid(row, 6)?), label(row, 7)?);
    let issued = Issued::new(currency(row, 1)?, bank);
    Ok(Card::new(card_id, label(row, 2)?, issued))
}

fn statements(
    connection: &Connection,
    query: MonthQuery,
    card: Card,
) -> rusqlite::Result<CardStatements> {
    let (owner, card_id) = (query.owner().to_string(), card.card_id().to_string());
    let recorded = Recorded::new(
        cycles(connection, &card_id)?,
        events(connection, &owner, &card_id)?,
        purchases(connection, &owner, &card_id)?,
    );
    let today = query.today().unwrap_or_else(|| query.month().first());
    of_card(card, recorded, today).map_err(|error| invalid(0, error))
}

/// Every card of the person, as a month names it.
pub(super) fn named_cards(
    connection: &Connection,
    query: MonthQuery,
) -> rusqlite::Result<Vec<Card>> {
    let sql = "SELECT c.card_id, c.currency, c.name, c.archived_at, c.icon, c.color,
                   b.bank_id, b.name, b.archived_at, b.icon, b.color
               FROM reports_cards c
               JOIN reports_banks b ON b.bank_id = c.bank_id AND b.owner_id = c.owner_id
               WHERE c.owner_id = ?1";
    let mut statement = connection.prepare(sql)?;
    let found = statement.query_map([query.owner().to_string()], card)?;
    found.collect()
}

pub(super) fn of_cards(
    connection: &Connection,
    query: MonthQuery,
) -> rusqlite::Result<Vec<CardStatements>> {
    let every = named_cards(connection, query)?.into_iter();
    every
        .map(|card| statements(connection, query, card))
        .collect()
}

fn tag(row: &Row<'_>) -> rusqlite::Result<Tag> {
    Ok(Tag::new(TagId::from(uuid(row, 0)?), label(row, 1)?))
}

pub(super) fn tags(connection: &Connection, query: MonthQuery) -> rusqlite::Result<Vec<Tag>> {
    let sql = "SELECT tag_id, name, archived_at, icon, color FROM reports_tags WHERE owner_id = ?1";
    let mut statement = connection.prepare(sql)?;
    let found = statement.query_map([query.owner().to_string()], tag)?;
    found.collect()
}

pub(super) fn interest(
    connection: &Connection,
    query: MonthQuery,
) -> rusqlite::Result<Option<TagId>> {
    let sql = "SELECT tag_id FROM reports_interest_tags WHERE owner_id = ?1";
    let row = params![query.owner().to_string()];
    let found = connection.query_row(sql, row, |row| uuid(row, 0).map(TagId::from));
    found.optional()
}

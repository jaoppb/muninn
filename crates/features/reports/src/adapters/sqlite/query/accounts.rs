//! The accounts of a month: the totals of its entries and what moved each balance.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_core::money::{Currency, Money};
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use crate::application::MonthQuery;
use crate::domain::{
    Account, AccountFacts, AccountId, Counted, Label, Month, Opening, Standing, Title, Totals,
};

/// A column that does not hold what the adapter wrote.
pub(super) fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

pub(super) fn uuid(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    let text: String = row.get(column)?;
    Uuid::parse_str(&text).map_err(|error| invalid(column, error))
}

pub(super) fn currency(row: &Row<'_>, column: usize) -> rusqlite::Result<Currency> {
    let text: String = row.get(column)?;
    text.parse().map_err(|error| invalid(column, error))
}

pub(super) fn label(row: &Row<'_>, column: usize) -> rusqlite::Result<Label> {
    let name: String = row.get(column)?;
    let since: Option<i64> = row.get(column.saturating_add(1))?;
    let standing = since
        .map(Instant::from_unix_millis)
        .map_or(Standing::Active, Standing::Archived);
    let key: Option<String> = row.get(column.saturating_add(2))?;
    let icon = key.map(|key| Icon::parse(&key)).transpose();
    let icon = icon.map_err(|error| invalid(column.saturating_add(2), error))?;
    let key: Option<String> = row.get(column.saturating_add(3))?;
    let color = key.map(|key| Color::parse(&key)).transpose();
    let color = color.map_err(|error| invalid(column.saturating_add(3), error))?;
    let label = Label::new(Title::new(&name), standing);
    Ok(label.drawn(icon).tinted(color))
}

fn account(row: &Row<'_>) -> rusqlite::Result<Account> {
    let date: String = row.get(7)?;
    let date = date.parse().map_err(|error| invalid(7, error))?;
    let balance = Money::new(row.get(5)?, currency(row, 6)?);
    let account_id = AccountId::from(uuid(row, 0)?);
    Ok(Account::new(
        account_id,
        label(row, 1)?,
        Opening::new(balance, date),
    ))
}

fn activity(
    connection: &Connection,
    query: MonthQuery,
    account: &Account,
) -> rusqlite::Result<Option<Totals>> {
    let row = params![
        query.owner().to_string(),
        account.account_id().to_string(),
        query.month().to_string(),
    ];
    let sql = "SELECT income, expenses FROM reports_account_totals
               WHERE owner_id = ?1 AND account_id = ?2 AND month = ?3";
    let held = account.currency();
    let found = connection.query_row(sql, row, |found| {
        let income = Money::new(found.get(0)?, held);
        Ok(Totals::new(income, Money::new(found.get(1)?, held)))
    });
    found.optional()
}

/// The whole months after the opening's one, and the days of that one, both before the month.
const BEFORE: &str = "SELECT
    (SELECT COALESCE(SUM(income - expenses), 0) FROM reports_account_totals
     WHERE owner_id = ?1 AND account_id = ?2 AND month > ?4 AND month < ?5)
    + (SELECT COALESCE(SUM(signed_minor_units), 0) FROM reports_entries
       WHERE owner_id = ?1 AND account_id = ?2 AND voided = 0 AND date >= ?3
         AND date <= ?4 || '-31' AND date < ?5 || '-01')
    + (SELECT COALESCE(SUM(CASE destination_account_id WHEN ?2 THEN minor_units
           ELSE -minor_units END), 0) FROM reports_transfers
       WHERE owner_id = ?1 AND (source_account_id = ?2 OR destination_account_id = ?2)
         AND voided = 0 AND date >= ?3 AND date < ?5 || '-01')
    + (SELECT COALESCE(SUM(minor_units), 0) FROM reports_card_payments
       WHERE owner_id = ?1 AND account_id = ?2 AND voided = 0 AND date >= ?3
         AND date < ?5 || '-01')";

const WITHIN: &str = "SELECT
    (SELECT COALESCE(SUM(signed_minor_units), 0) FROM reports_entries
     WHERE owner_id = ?1 AND account_id = ?2 AND voided = 0 AND date >= ?3
       AND date >= ?4 || '-01' AND date <= ?4 || '-31')
    + (SELECT COALESCE(SUM(CASE destination_account_id WHEN ?2 THEN minor_units
           ELSE -minor_units END), 0) FROM reports_transfers
       WHERE owner_id = ?1 AND (source_account_id = ?2 OR destination_account_id = ?2)
         AND voided = 0 AND date >= ?3 AND date >= ?4 || '-01' AND date <= ?4 || '-31')
    + (SELECT COALESCE(SUM(minor_units), 0) FROM reports_card_payments
       WHERE owner_id = ?1 AND account_id = ?2 AND voided = 0 AND date >= ?3
         AND date >= ?4 || '-01' AND date <= ?4 || '-31')";

fn counted(
    connection: &Connection,
    query: MonthQuery,
    account: &Account,
) -> rusqlite::Result<Counted> {
    let (owner, account_id) = (query.owner().to_string(), account.account_id().to_string());
    let opened = account.opening().date();
    let (from, month) = (opened.to_string(), query.month().to_string());
    let opening_month = Month::containing(opened).to_string();
    let row = params![owner, account_id, from, opening_month, month];
    let before = connection.query_row(BEFORE, row, |found| found.get(0))?;
    let row = params![owner, account_id, from, month];
    let within = connection.query_row(WITHIN, row, |found| found.get(0))?;
    let held = account.currency();
    Ok(Counted::new(
        Money::new(before, held),
        Money::new(within, held),
    ))
}

pub(super) fn of_month(
    connection: &Connection,
    query: MonthQuery,
) -> rusqlite::Result<Vec<AccountFacts>> {
    let sql = "SELECT account_id, name, archived_at, icon, color, opening_minor_units, currency, opening_date
               FROM reports_accounts WHERE owner_id = ?1";
    let mut statement = connection.prepare(sql)?;
    let accounts = statement.query_map([query.owner().to_string()], account)?;
    let accounts = accounts.collect::<rusqlite::Result<Vec<_>>>()?;
    let facts = accounts.into_iter().map(|account| {
        let activity = activity(connection, query, &account)?;
        let counted = counted(connection, query, &account)?;
        Ok(AccountFacts::new(account, activity, counted))
    });
    facts.collect()
}

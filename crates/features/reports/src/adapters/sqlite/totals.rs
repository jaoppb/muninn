//! The monthly totals, moved one entry at a time.

use rusqlite::{Transaction, params};

use crate::adapters::changes::Posted;
use crate::domain::Month;

/// Whether an entry goes into the totals or comes out of them.
#[derive(Debug, Clone, Copy)]
enum Sign {
    Added,
    Removed,
}

impl Sign {
    const fn signed(self, value: i64) -> i64 {
        match self {
            Self::Added => value,
            Self::Removed => value.saturating_neg(),
        }
    }
}

/// An entry on its way into the totals or out of them.
#[derive(Debug, Clone, Copy)]
pub(super) struct Posting<'entry> {
    posted: &'entry Posted,
    sign: Sign,
}

impl<'entry> Posting<'entry> {
    pub(super) const fn added(posted: &'entry Posted) -> Self {
        Self {
            posted,
            sign: Sign::Added,
        }
    }

    pub(super) const fn removed(posted: &'entry Posted) -> Self {
        Self {
            posted,
            sign: Sign::Removed,
        }
    }
}

/// What one entry adds to a row of totals: below zero when it comes out.
struct Delta<'entry> {
    owner: &'entry str,
    month: String,
    currency: &'static str,
    /// Income, expenses and the count of entries.
    amounts: [i64; 3],
}

fn delta<'entry>(owner: &'entry str, posting: Posting<'_>) -> Delta<'entry> {
    let Posting { posted, sign } = posting;
    let signed = posted.signed().minor_units();
    let income = signed.max(0);
    let expenses = signed.min(0).saturating_neg();
    Delta {
        owner,
        month: Month::containing(posted.date()).to_string(),
        currency: posted.signed().currency().code(),
        amounts: [sign.signed(income), sign.signed(expenses), sign.signed(1)],
    }
}

fn account(
    transaction: &Transaction<'_>,
    delta: &Delta<'_>,
    account_id: &str,
) -> rusqlite::Result<()> {
    let [income, expenses, count] = delta.amounts;
    let row = params![
        delta.owner,
        account_id,
        delta.month,
        delta.currency,
        income,
        expenses,
        count,
    ];
    transaction.execute(
        "INSERT INTO reports_account_totals VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT (owner_id, account_id, month) DO UPDATE SET
             income = income + ?5, expenses = expenses + ?6, entries = entries + ?7",
        row,
    )?;
    Ok(())
}

fn tag(transaction: &Transaction<'_>, delta: &Delta<'_>, tag_id: &str) -> rusqlite::Result<()> {
    let [income, expenses, count] = delta.amounts;
    let row = params![
        delta.owner,
        delta.month,
        delta.currency,
        tag_id,
        income,
        expenses,
        count,
    ];
    transaction.execute(
        "INSERT INTO reports_tag_totals VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT (owner_id, month, currency, tag_id) DO UPDATE SET
             income = income + ?5, expenses = expenses + ?6, entries = entries + ?7",
        row,
    )?;
    Ok(())
}

fn overlap(transaction: &Transaction<'_>, delta: &Delta<'_>) -> rusqlite::Result<()> {
    let row = params![delta.owner, delta.month, delta.currency, delta.amounts[2]];
    transaction.execute(
        "INSERT INTO reports_overlaps VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (owner_id, month, currency) DO UPDATE SET entries = entries + ?4",
        row,
    )?;
    Ok(())
}

fn cards(transaction: &Transaction<'_>, delta: &Delta<'_>) -> rusqlite::Result<()> {
    let [_, expenses, count] = delta.amounts;
    let row = params![delta.owner, delta.month, delta.currency, expenses, count];
    transaction.execute(
        "INSERT INTO reports_card_totals VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (owner_id, month, currency) DO UPDATE SET
             expenses = expenses + ?4, entries = entries + ?5",
        row,
    )?;
    Ok(())
}

fn prune(transaction: &Transaction<'_>, delta: &Delta<'_>) -> rusqlite::Result<()> {
    for table in [
        "reports_account_totals",
        "reports_card_totals",
        "reports_tag_totals",
        "reports_overlaps",
    ] {
        let query =
            format!("DELETE FROM {table} WHERE owner_id = ?1 AND month = ?2 AND entries = 0");
        transaction.execute(&query, [delta.owner, &delta.month])?;
    }
    Ok(())
}

/// Puts an entry of `owner` into the totals of its month, or takes it out.
pub(super) fn post(
    transaction: &Transaction<'_>,
    owner: &str,
    posting: Posting<'_>,
) -> rusqlite::Result<()> {
    let posted = posting.posted;
    let delta = delta(owner, posting);
    match posted.account() {
        Some(held) => account(transaction, &delta, &held.to_string())?,
        None => cards(transaction, &delta)?,
    }
    if posted.tags().is_empty() {
        tag(transaction, &delta, "")?;
    }
    for tag_id in posted.tags() {
        tag(transaction, &delta, &tag_id.to_string())?;
    }
    if posted.tags().len() > 1 {
        overlap(transaction, &delta)?;
    }
    prune(transaction, &delta)
}

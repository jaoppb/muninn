//! The entry rows. Every change takes the old values out of the totals and puts the new ones in.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_shared::store::events::StreamPosition;
use rusqlite::{OptionalExtension as _, Row, Transaction, params};

use super::totals::{Posting, post};
use crate::adapters::changes::{EntryChange, Posted};
use crate::domain::{AccountId, TagId};

/// Which entry, and whose.
struct Target {
    kind: String,
    entry_id: String,
    owner: String,
}

fn uuid(text: &str) -> Result<Uuid, Cause> {
    Ok(Uuid::parse_str(text)?)
}

/// The text columns of a counted entry. A card purchase has no account.
struct Columns {
    account: Option<String>,
    currency: String,
    date: String,
}

fn columns(row: &Row<'_>) -> rusqlite::Result<Columns> {
    Ok(Columns {
        account: row.get(0)?,
        currency: row.get(2)?,
        date: row.get(3)?,
    })
}

fn tags(transaction: &Transaction<'_>, target: &Target) -> Result<Vec<TagId>, Cause> {
    let query = "SELECT tag_id FROM reports_entry_tags WHERE kind = ?1 AND entry_id = ?2";
    let mut statement = transaction.prepare(query)?;
    let found = statement.query_map([&target.kind, &target.entry_id], |row| row.get(0))?;
    let found = found.collect::<rusqlite::Result<Vec<String>>>()?;
    found
        .iter()
        .map(|text| uuid(text).map(TagId::from))
        .collect()
}

/// The values the totals hold for the entry, none once it is voided or before it exists.
fn counted(transaction: &Transaction<'_>, target: &Target) -> Result<Option<Posted>, Cause> {
    let query = "SELECT account_id, signed_minor_units, currency, date FROM reports_entries
                 WHERE kind = ?1 AND entry_id = ?2 AND voided = 0";
    let found = transaction.query_row(query, [&target.kind, &target.entry_id], |row| {
        Ok((columns(row)?, row.get::<_, i64>(1)?))
    });
    let Some((
        Columns {
            account,
            currency,
            date,
        },
        signed,
    )) = found.optional()?
    else {
        return Ok(None);
    };
    let account = account.map(|text| uuid(&text).map(AccountId::from));
    let account = account.transpose()?;
    let signed = Money::new(signed, currency.parse()?);
    let posted = Posted::new(account, signed, date.parse()?);
    Ok(Some(posted.tagged(tags(transaction, target)?)))
}

fn store(transaction: &Transaction<'_>, target: &Target, posted: &Posted) -> Result<(), Cause> {
    let row = params![
        target.kind,
        target.entry_id,
        target.owner,
        posted.account().map(|found| found.to_string()),
        posted.signed().minor_units(),
        posted.signed().currency().code(),
        posted.date().to_string(),
    ];
    transaction.execute(
        "INSERT INTO reports_entries (kind, entry_id, owner_id, account_id, signed_minor_units,
             currency, date, voided) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)
         ON CONFLICT (kind, entry_id) DO UPDATE SET account_id = ?4, signed_minor_units = ?5,
             currency = ?6, date = ?7",
        row,
    )?;
    retag(transaction, target, posted.tags())
}

fn retag(transaction: &Transaction<'_>, target: &Target, tags: &[TagId]) -> Result<(), Cause> {
    let key = [&target.kind, &target.entry_id];
    transaction.execute(
        "DELETE FROM reports_entry_tags WHERE kind = ?1 AND entry_id = ?2",
        key,
    )?;
    let query = "INSERT INTO reports_entry_tags (kind, entry_id, tag_id) VALUES (?1, ?2, ?3)";
    for tag_id in tags {
        transaction.execute(query, [key[0], key[1], &tag_id.to_string()])?;
    }
    Ok(())
}

fn void(transaction: &Transaction<'_>, target: &Target) -> Result<(), Cause> {
    let query = "UPDATE reports_entries SET voided = 1 WHERE kind = ?1 AND entry_id = ?2";
    transaction.execute(query, [&target.kind, &target.entry_id])?;
    Ok(())
}

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    change: EntryChange,
) -> Result<(), Cause> {
    let target = Target {
        kind: stream.stream_type().to_owned(),
        entry_id: stream.stream_id().to_string(),
        owner: stream.owner().to_string(),
    };
    if let Some(old) = counted(transaction, &target)? {
        post(transaction, &target.owner, Posting::removed(&old))?;
    }
    match change {
        EntryChange::Put(posted) => {
            store(transaction, &target, &posted)?;
            post(transaction, &target.owner, Posting::added(&posted))?;
            Ok(())
        }
        EntryChange::Void => void(transaction, &target),
    }
}

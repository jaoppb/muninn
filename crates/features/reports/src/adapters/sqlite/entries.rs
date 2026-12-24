//! The entry rows. Every change takes the old values out of the totals and puts the new ones in.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::{InstallmentCount, InstallmentPlan, Money};
use muninn_shared::store::events::StreamPosition;
use rusqlite::{OptionalExtension as _, Row, Transaction, params};

use super::methods::stored_method;
use super::refunds;
use super::totals::{Posting, post};
use crate::adapters::changes::{Carded, EntryChange, Holder, Posted, RefundChange};
use crate::domain::{AccountId, CardId, Method, TagId};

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
    card: Option<String>,
    currency: String,
    date: String,
}

fn columns(row: &Row<'_>) -> rusqlite::Result<Columns> {
    Ok(Columns {
        account: row.get(0)?,
        card: row.get(4)?,
        currency: row.get(2)?,
        date: row.get(3)?,
    })
}

/// What the row is on. The totals need no installments, so a card purchase reads as one.
fn holder(columns: &Columns) -> Result<Holder, Cause> {
    if let Some(account) = &columns.account {
        let account = AccountId::from(uuid(account)?);
        return Ok(Holder::Account(account, Method::Unstated));
    }
    let card = columns.card.as_deref().ok_or("neither account nor card")?;
    let card = CardId::from(uuid(card)?);
    Ok(Holder::Card(Carded::new(card, InstallmentPlan::default())))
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
    let query =
        "SELECT account_id, signed_minor_units, currency, date, card_id FROM reports_entries
                 WHERE kind = ?1 AND entry_id = ?2 AND voided = 0";
    let found = transaction.query_row(query, [&target.kind, &target.entry_id], |row| {
        Ok((columns(row)?, row.get::<_, i64>(1)?))
    });
    let Some((columns, signed)) = found.optional()? else {
        return Ok(None);
    };
    let signed = Money::new(signed, columns.currency.parse()?);
    let posted = Posted::new(holder(&columns)?, signed, columns.date.parse()?);
    let refunds = refunds::of_entry(transaction, &target.entry_id)?;
    let posted = posted.tagged(tags(transaction, target)?);
    Ok(Some(posted.refunded(refunds)))
}

const CHARGED: &str = "UPDATE reports_entries SET card_id = ?3, installments = ?4,
         installments_kept = ?5, installments_total = ?6
     WHERE kind = ?1 AND entry_id = ?2";

/// Writes the card and the installments of the row, none on an account.
fn charged(transaction: &Transaction<'_>, target: &Target, posted: &Posted) -> Result<(), Cause> {
    let carded = posted.card();
    let plan = carded.map_or_default(Carded::plan);
    let money = posted.signed();
    let billed = Money::new(money.minor_units().saturating_neg(), money.currency());
    let kept = plan.cancelled_after();
    let row = params![
        target.kind,
        target.entry_id,
        carded.map(|found| found.card().to_string()),
        plan.count().get(),
        kept.map(InstallmentCount::get),
        kept.map(|_| plan.total(billed).minor_units()),
    ];
    transaction.execute(CHARGED, row)?;
    Ok(())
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
        stored_method(posted.holder()),
    ];
    transaction.execute(
        "INSERT INTO reports_entries (kind, entry_id, owner_id, account_id, signed_minor_units,
             currency, date, voided, method) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8)
         ON CONFLICT (kind, entry_id) DO UPDATE SET account_id = ?4, signed_minor_units = ?5,
             currency = ?6, date = ?7, method = ?8",
        row,
    )?;
    charged(transaction, target, posted)?;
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

/// Takes the purchase out of the totals, notes the refund and puts it back.
pub(super) fn refund(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    change: RefundChange,
) -> Result<(), Cause> {
    let target = Target {
        kind: "entries.expense".to_owned(),
        entry_id: stream.stream_id().to_string(),
        owner: stream.owner().to_string(),
    };
    if let Some(old) = counted(transaction, &target)? {
        post(transaction, &target.owner, Posting::removed(&old))?;
    }
    refunds::note(transaction, &target.entry_id, change)?;
    if let Some(new) = counted(transaction, &target)? {
        post(transaction, &target.owner, Posting::added(&new))?;
    }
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
            let refunds = refunds::of_entry(transaction, &target.entry_id)?;
            let posted = posted.refunded(refunds);
            post(transaction, &target.owner, Posting::added(&posted))?;
            Ok(())
        }
        EntryChange::Void => void(transaction, &target),
    }
}

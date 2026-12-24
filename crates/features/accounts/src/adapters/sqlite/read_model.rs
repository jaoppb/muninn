//! `accounts.bank_accounts`: one row per account, from the account's own events.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::bank_columns::{saved, typed};
use super::codec::{ARCHIVED, AccountCodec, CORRECTED, OPENED, REDRAWN, RENAMED, TINTED};
use crate::domain::{AccountDetails, AccountEvent, AccountName, Opening};

/// The read model of bank accounts.
#[derive(Debug, Clone, Copy, Default)]
pub struct AccountsReadModel;

fn decoded(event: &StoredEvent) -> Result<AccountEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the account is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    AccountCodec.decode(record)
}

fn insert(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &AccountDetails,
) -> Result<(), Cause> {
    let opening = details.opening();
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        details.name().as_str(),
        typed(details.bank()),
        opening.balance().minor_units(),
        opening.balance().currency().code(),
        opening.date().to_string(),
        i64::try_from(stream.version().get().get())?,
        details.icon().map(Icon::key),
        saved(details.bank()),
        details.color().map(Color::key),
    ];
    let query = "INSERT INTO accounts_bank_accounts (account_id, owner_id, name, institution,
                 opening_minor_units, currency, opening_date, version, icon, bank_id,
                 color)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)";
    transaction.execute(query, row)?;
    Ok(())
}

fn rename(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    name: &AccountName,
) -> Result<(), Cause> {
    let row = params![
        name.as_str(),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE accounts_bank_accounts SET name = ?1, version = ?2 WHERE account_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn correct(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    opening: Opening,
) -> Result<(), Cause> {
    let row = params![
        opening.balance().minor_units(),
        opening.date().to_string(),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE accounts_bank_accounts
                 SET opening_minor_units = ?1, opening_date = ?2, version = ?3
                 WHERE account_id = ?4";
    transaction.execute(query, row)?;
    Ok(())
}

fn archive(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    at: Instant,
) -> Result<(), Cause> {
    let row = params![
        at.unix_millis(),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE accounts_bank_accounts SET archived_at = ?1, version = ?2
                 WHERE account_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn redraw(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    icon: Option<Icon>,
) -> Result<(), Cause> {
    let row = params![
        icon.map(Icon::key),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE accounts_bank_accounts SET icon = ?1, version = ?2 WHERE account_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn retint(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    color: Option<Color>,
) -> Result<(), Cause> {
    let row = params![
        color.map(Color::key),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE accounts_bank_accounts SET color = ?1, version = ?2 WHERE account_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

impl ReadModel for AccountsReadModel {
    fn name(&self) -> &'static str {
        "accounts.bank_accounts"
    }

    fn revision(&self) -> u32 {
        4
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[OPENED, RENAMED, CORRECTED, ARCHIVED, REDRAWN, TINTED]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let stream = event.envelope().stream();
        match decoded(event)? {
            AccountEvent::Opened(details) => insert(transaction, stream, &details),
            AccountEvent::Renamed(name) => rename(transaction, stream, &name),
            AccountEvent::OpeningCorrected(opening) => correct(transaction, stream, opening),
            AccountEvent::Archived => {
                let at = event.envelope().context().occurred_at();
                archive(transaction, stream, at)
            }
            AccountEvent::IconChanged(icon) => redraw(transaction, stream, icon),
            AccountEvent::ColorChanged(color) => retint(transaction, stream, color),
        }
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM accounts_bank_accounts", [])?;
        Ok(())
    }
}

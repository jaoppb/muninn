//! [`Accounts`] over the read model and the event stream.

use muninn_core::Uuid;
use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::color::Color;
use muninn_core::event_store::{
    AppendError, Cause, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamVersion,
    StreamWrite,
};
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;
use muninn_core::money::Money;
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use super::{AccountCodec, SqliteAccounts, port_error};
use crate::application::{AccountChange, Accounts, PageQuery, PortError, WriteError};
use crate::domain::{
    AccountBank, AccountDetails, AccountEvent, AccountKey, AccountName, AccountProfile,
    BankAccount, BankAccountId, BankId, Institution, Opening,
};

const SELECT: &str = "SELECT account_id, owner_id, name, institution, opening_minor_units,
    currency, opening_date, archived_at, version, icon, bank_id, color FROM accounts_bank_accounts";

/// A column that does not hold what the adapter wrote.
fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn uuid(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    let text: String = row.get(column)?;
    Uuid::parse_str(&text).map_err(|error| invalid(column, error))
}

fn opening(row: &Row<'_>) -> rusqlite::Result<Opening> {
    let currency = row.get::<_, String>(5)?.parse();
    let currency = currency.map_err(|error| invalid(5, error))?;
    let date: Result<CalendarDate, _> = row.get::<_, String>(6)?.parse();
    let date = date.map_err(|error| invalid(6, error))?;
    Ok(Opening::new(Money::new(row.get(4)?, currency), date))
}

fn icon(row: &Row<'_>) -> rusqlite::Result<Option<Icon>> {
    let key: Option<String> = row.get(9)?;
    let icon = key.map(|key| Icon::parse(&key)).transpose();
    icon.map_err(|error| invalid(9, error))
}

fn color(row: &Row<'_>) -> rusqlite::Result<Option<Color>> {
    let key: Option<String> = row.get(11)?;
    let color = key.map(|key| Color::parse(&key)).transpose();
    color.map_err(|error| invalid(11, error))
}

/// The saved bank, or else the typed institution: the table holds exactly one.
fn bank(row: &Row<'_>) -> rusqlite::Result<AccountBank> {
    if row.get::<_, Option<String>>(10)?.is_some() {
        return Ok(AccountBank::Saved(BankId::from(uuid(row, 10)?)));
    }
    let institution = Institution::parse(&row.get::<_, String>(3)?);
    let institution = institution.map_err(|error| invalid(3, error))?;
    Ok(AccountBank::Institution(institution))
}

fn account(row: &Row<'_>) -> rusqlite::Result<BankAccount> {
    let name = AccountName::parse(&row.get::<_, String>(2)?);
    let name = name.map_err(|error| invalid(2, error))?;
    let details = AccountDetails::new(name, bank(row)?, opening(row)?);
    let account = BankAccount::new(details.drawn(icon(row)?).tinted(color(row)?));
    if row.get::<_, Option<i64>>(7)?.is_none() {
        return Ok(account);
    }
    let archived = account.after(&AccountEvent::Archived);
    archived.map_err(|error| invalid(7, error))
}

fn profile(row: &Row<'_>) -> rusqlite::Result<AccountProfile> {
    let owner = UserId::from(uuid(row, 1)?);
    let key = AccountKey::new(owner, BankAccountId::from(uuid(row, 0)?));
    let version = u64::try_from(row.get::<_, i64>(8)?).map_err(|error| invalid(8, error))?;
    let version = version.try_into().map_err(|error| invalid(8, error))?;
    let version = StreamVersion::new(version);
    let since = row
        .get::<_, Option<i64>>(7)?
        .map(Instant::from_unix_millis);
    Ok(AccountProfile::new(key, account(row)?, version).since(since))
}

fn select_by_id(
    connection: &Connection,
    account_id: BankAccountId,
) -> rusqlite::Result<Option<AccountProfile>> {
    let query = format!("{SELECT} WHERE account_id = ?1");
    let found = connection.query_row(&query, [account_id.to_string()], profile);
    found.optional()
}

fn select_page(
    connection: &Connection,
    owner: UserId,
    page: PageQuery,
) -> rusqlite::Result<Vec<AccountProfile>> {
    let query = format!(
        "{SELECT} WHERE owner_id = ?1 AND (?2 IS NULL OR account_id < ?2)
         ORDER BY account_id DESC LIMIT ?3"
    );
    let row = params![
        owner.to_string(),
        page.cursor().map(|account_id| account_id.to_string()),
        page.reach(),
    ];
    let mut statement = connection.prepare(&query)?;
    let accounts = statement.query_map(row, profile)?;
    accounts.collect()
}

impl SqliteAccounts {
    async fn read<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let done = self.store().call(move |connection| job(connection));
        done.await.map_err(port_error)
    }
}

/// Why an append failed.
fn refused(change: &AccountChange, error: AppendError) -> WriteError {
    use AppendError::{NotFound, VersionConflict};
    let new = change.expected() == ExpectedVersion::NoStream;
    match error {
        VersionConflict { .. } | NotFound if new => WriteError::IdTaken,
        VersionConflict { .. } => WriteError::Stale,
        other => port_error(other).into(),
    }
}

impl Accounts for SqliteAccounts {
    async fn by_id(&self, account_id: BankAccountId) -> Result<Option<AccountProfile>, PortError> {
        self.read(move |connection| select_by_id(connection, account_id))
            .await
    }

    async fn list(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> Result<Vec<AccountProfile>, PortError> {
        self.read(move |connection| select_page(connection, owner, query))
            .await
    }

    async fn write(&self, change: AccountChange) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.account_id());
        let accounts = self.store().events::<BankAccount, _>(AccountCodec);
        let appended = accounts.append(stream, write).await;
        appended.map(drop).map_err(|error| refused(&change, error))
    }
}

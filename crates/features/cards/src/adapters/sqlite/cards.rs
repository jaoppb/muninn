//! [`Cards`] over the read model and the event stream.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::{
    AppendError, Cause, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamVersion,
    StreamWrite,
};
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;
use muninn_core::money::{InstallmentRefund, Money};
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use super::{CardCodec, SqliteCards, cycles, port_error};
use crate::application::{CardChange, Cards, PageQuery, PortError, WriteError};
use crate::domain::{
    BankId, CardBank, CardDetails, CardEvent, CardKey, CardLabels, CardName, CardProfile,
    CreditCard, CreditCardId, CreditLimit, Cycle, CycleHistory, DayOfMonth, LastFour, ProductKey,
};

const SELECT: &str = "SELECT card_id, owner_id, name, bank_id, limit_minor_units, currency,
    closing_day, due_day, archived_at, version, icon,
    product, last_four, color, installment_refund FROM cards_credit_cards";

/// A column that does not hold what the adapter wrote.
fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn uuid(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    let text: String = row.get(column)?;
    Uuid::parse_str(&text).map_err(|error| invalid(column, error))
}

fn optional<T, E: Into<Cause>>(
    row: &Row<'_>,
    column: usize,
    parse: impl FnOnce(&str) -> Result<T, E>,
) -> rusqlite::Result<Option<T>> {
    let text: Option<String> = row.get(column)?;
    let found = text.map(|text| parse(&text)).transpose();
    found.map_err(|error| invalid(column, error))
}

fn bank(row: &Row<'_>) -> rusqlite::Result<CardBank> {
    let bank_id = BankId::from(uuid(row, 3)?);
    let product = optional(row, 11, ProductKey::parse)?;
    let digits = optional(row, 12, LastFour::parse)?;
    Ok(CardBank::new(bank_id).as_product(product).ending(digits))
}

fn details(row: &Row<'_>) -> rusqlite::Result<CardDetails> {
    let name = CardName::parse(&row.get::<_, String>(2)?);
    let name = name.map_err(|error| invalid(2, error))?;
    let labels = CardLabels::new(name, bank(row)?);
    Ok(CardDetails::new(labels, limit(row)?, cycle(row)?))
}

fn limit(row: &Row<'_>) -> rusqlite::Result<CreditLimit> {
    let currency = row.get::<_, String>(5)?.parse();
    let currency = currency.map_err(|error| invalid(5, error))?;
    let limit = CreditLimit::new(Money::new(row.get(4)?, currency));
    limit.map_err(|error| invalid(4, error))
}

fn day(row: &Row<'_>, column: usize) -> rusqlite::Result<DayOfMonth> {
    DayOfMonth::new(row.get(column)?).map_err(|error| invalid(column, error))
}

fn cycle(row: &Row<'_>) -> rusqlite::Result<Cycle> {
    Ok(Cycle::new(day(row, 6)?, day(row, 7)?))
}

fn icon(row: &Row<'_>) -> rusqlite::Result<Option<Icon>> {
    optional(row, 10, Icon::parse)
}

fn card(row: &Row<'_>) -> rusqlite::Result<CreditCard> {
    let card = CreditCard::new(details(row)?).drawn(icon(row)?);
    let card = card.tinted(optional(row, 13, Color::parse)?);
    let rule = InstallmentRefund::parse(&row.get::<_, String>(14)?);
    let card = card.refunding(rule.ok_or_else(|| invalid(14, "unknown installment refund"))?);
    if row.get::<_, Option<i64>>(8)?.is_none() {
        return Ok(card);
    }
    let archived = card.after(&CardEvent::Archived);
    archived.map_err(|error| invalid(8, error))
}

fn profile(row: &Row<'_>) -> rusqlite::Result<CardProfile> {
    let owner = UserId::from(uuid(row, 1)?);
    let key = CardKey::new(owner, CreditCardId::from(uuid(row, 0)?));
    let version = u64::try_from(row.get::<_, i64>(9)?).map_err(|error| invalid(9, error))?;
    let version = version.try_into().map_err(|error| invalid(9, error))?;
    let version = StreamVersion::new(version);
    let since = row.get::<_, Option<i64>>(8)?.map(Instant::from_unix_millis);
    Ok(CardProfile::new(key, card(row)?, version).since(since))
}

fn select_by_id(
    connection: &Connection,
    card_id: CreditCardId,
) -> rusqlite::Result<Option<CardProfile>> {
    let query = format!("{SELECT} WHERE card_id = ?1");
    let found = connection.query_row(&query, [card_id.to_string()], profile);
    found.optional()
}

fn select_page(
    connection: &Connection,
    owner: UserId,
    page: PageQuery,
) -> rusqlite::Result<Vec<CardProfile>> {
    let query = format!(
        "{SELECT} WHERE owner_id = ?1 AND (?2 IS NULL OR card_id < ?2)
         ORDER BY card_id DESC LIMIT ?3"
    );
    let row = params![
        owner.to_string(),
        page.cursor().map(|card_id| card_id.to_string()),
        page.reach(),
    ];
    let mut statement = connection.prepare(&query)?;
    let cards = statement.query_map(row, profile)?;
    cards.collect()
}

impl SqliteCards {
    async fn read<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let done = self.store().call(move |connection| job(connection));
        done.await.map_err(port_error)
    }
}

/// Why an append failed.
fn refused(change: &CardChange, error: AppendError) -> WriteError {
    use AppendError::{NotFound, VersionConflict};
    let new = change.expected() == ExpectedVersion::NoStream;
    match error {
        VersionConflict { .. } | NotFound if new => WriteError::IdTaken,
        VersionConflict { .. } => WriteError::Stale,
        other => port_error(other).into(),
    }
}

impl Cards for SqliteCards {
    async fn by_id(&self, card_id: CreditCardId) -> Result<Option<CardProfile>, PortError> {
        self.read(move |connection| select_by_id(connection, card_id))
            .await
    }

    async fn list(&self, owner: UserId, query: PageQuery) -> Result<Vec<CardProfile>, PortError> {
        self.read(move |connection| select_page(connection, owner, query))
            .await
    }

    async fn cycles(&self, card_id: CreditCardId) -> Result<CycleHistory, PortError> {
        self.read(move |connection| cycles::history(connection, card_id))
            .await
    }

    async fn write(&self, change: CardChange) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.card_id());
        let cards = self.store().events::<CreditCard, _>(CardCodec);
        let appended = cards.append(stream, write).await;
        appended.map(drop).map_err(|error| refused(&change, error))
    }
}

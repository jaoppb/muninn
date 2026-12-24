//! [`ItemRepository`] over the read model and the event stream.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    AppendError, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamVersion, StreamWrite,
};
use muninn_core::ids::UserId;
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use super::{SqliteItems, SqliteKind, port_error};
use crate::application::{Filter, ItemChange, ItemRepository, PageQuery, PortError, WriteError};
use crate::domain::{
    Color, Icon, Item, ItemEvent, ItemKey, ItemProfile, ItemState, Label, Name, NameKey, SearchKey,
};

fn select<K: SqliteKind>() -> String {
    let (column, table) = (K::ID_COLUMN, K::TABLE);
    format!("SELECT {column}, owner_id, name, archived_at, version, icon, color FROM {table}")
}

/// A column that does not hold what the adapter wrote.
fn invalid(column: usize, error: impl Into<muninn_core::event_store::Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn uuid(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    let text: String = row.get(column)?;
    Uuid::parse_str(&text).map_err(|error| invalid(column, error))
}

fn color(row: &Row<'_>) -> rusqlite::Result<Option<Color>> {
    let key: Option<String> = row.get(6)?;
    let color = key.map(|key| Color::parse(&key)).transpose();
    color.map_err(|error| invalid(6, error))
}

fn item<K: SqliteKind>(row: &Row<'_>) -> rusqlite::Result<Item<K>> {
    let name = Name::parse(&row.get::<_, String>(2)?).map_err(|error| invalid(2, error))?;
    let icon: Option<String> = row.get(5)?;
    let icon = icon.map(|key| Icon::parse(&key)).transpose();
    let icon = icon.map_err(|error| invalid(5, error))?;
    let item = Item::new(Label::new(name, icon).tinted(color(row)?));
    if row.get::<_, Option<i64>>(3)?.is_none() {
        return Ok(item);
    }
    let archived = item.after(&ItemEvent::Archived);
    archived.map_err(|error| invalid(3, error))
}

fn profile<K: SqliteKind>(row: &Row<'_>) -> rusqlite::Result<ItemProfile<K>> {
    let key = ItemKey::new(UserId::from(uuid(row, 1)?), K::ItemId::from(uuid(row, 0)?));
    let version = u64::try_from(row.get::<_, i64>(4)?).map_err(|error| invalid(4, error))?;
    let version = version.try_into().map_err(|error| invalid(4, error))?;
    let since = row
        .get::<_, Option<i64>>(3)?
        .map(Instant::from_unix_millis);
    let profile = ItemProfile::new(key, item(row)?, StreamVersion::new(version));
    Ok(profile.since(since))
}

fn select_by_id<K: SqliteKind>(
    connection: &Connection,
    item_id: K::ItemId,
) -> rusqlite::Result<Option<ItemProfile<K>>> {
    let query = format!("{} WHERE {} = ?1", select::<K>(), K::ID_COLUMN);
    let found = connection.query_row(&query, [item_id.to_string()], profile);
    found.optional()
}

fn select_named<K: SqliteKind>(
    connection: &Connection,
    owner: UserId,
    name: &NameKey,
) -> rusqlite::Result<Option<ItemProfile<K>>> {
    let query = format!("{} WHERE owner_id = ?1 AND name_key = ?2", select::<K>());
    let row = params![owner.to_string(), name.as_str()];
    connection.query_row(&query, row, profile).optional()
}

const fn archived(filter: Filter) -> Option<bool> {
    match filter {
        Filter::All => None,
        Filter::Only(state) => Some(matches!(state, ItemState::Archived)),
    }
}

fn select_page<K: SqliteKind>(
    connection: &Connection,
    owner: UserId,
    page: &PageQuery<K::ItemId>,
) -> rusqlite::Result<Vec<ItemProfile<K>>> {
    let query = format!(
        "{select} WHERE owner_id = ?1 AND (?2 IS NULL OR (archived_at IS NOT NULL) = ?2)
         AND (?3 IS NULL OR {column} < ?3) AND (?5 IS NULL OR instr(name_key, ?5) > 0)
         ORDER BY {column} DESC LIMIT ?4",
        select = select::<K>(),
        column = K::ID_COLUMN,
    );
    let row = params![
        owner.to_string(),
        archived(page.filter()),
        page.cursor().map(|item_id| item_id.to_string()),
        page.reach(),
        page.search().map(SearchKey::as_str),
    ];
    let mut statement = connection.prepare(&query)?;
    let items = statement.query_map(row, profile)?;
    items.collect()
}

const fn name_of(event: &ItemEvent) -> Option<&Name> {
    match event {
        ItemEvent::Created(label) => Some(label.name()),
        ItemEvent::Renamed(name) => Some(name),
        ItemEvent::Archived
        | ItemEvent::Unarchived
        | ItemEvent::IconChanged(_)
        | ItemEvent::ColorChanged(_) => None,
    }
}

impl<K: SqliteKind> SqliteItems<K> {
    async fn read<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let done = self.store().call(move |connection| job(connection));
        done.await.map_err(port_error)
    }

    /// Why an append failed: the read model refuses a taken name.
    async fn refused(&self, change: &ItemChange<K>, error: AppendError) -> WriteError {
        use AppendError::{NotFound, VersionConflict};
        let new = change.expected() == ExpectedVersion::NoStream;
        match error {
            VersionConflict { .. } | NotFound if new => WriteError::IdTaken,
            VersionConflict { .. } => WriteError::Stale,
            other => self.unless_named(change, other).await,
        }
    }

    async fn unless_named(&self, change: &ItemChange<K>, error: AppendError) -> WriteError {
        let asked = name_of(change.event()).map(Name::key);
        let holder = match asked {
            Some(name) => self.named(change.key().owner(), &name).await,
            None => Ok(None),
        };
        let taken = holder.map(|item| item.is_some_and(|item| item.key() != change.key()));
        match taken {
            Ok(true) => WriteError::NameTaken,
            _ => port_error(error).into(),
        }
    }
}

impl<K: SqliteKind> ItemRepository for SqliteItems<K> {
    type Kind = K;

    async fn by_id(&self, item_id: K::ItemId) -> Result<Option<ItemProfile<K>>, PortError> {
        self.read(move |connection| select_by_id(connection, item_id))
            .await
    }

    async fn named(
        &self,
        owner: UserId,
        name: &NameKey,
    ) -> Result<Option<ItemProfile<K>>, PortError> {
        let name = name.clone();
        self.read(move |connection| select_named(connection, owner, &name))
            .await
    }

    async fn list(
        &self,
        owner: UserId,
        query: PageQuery<K::ItemId>,
    ) -> Result<Vec<ItemProfile<K>>, PortError> {
        self.read(move |connection| select_page(connection, owner, &query))
            .await
    }

    async fn write(&self, change: ItemChange<K>) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.item_id());
        let items = self.store().events::<Item<K>, _>(K::Codec::default());
        match items.append(stream, write).await {
            Ok(_) => Ok(()),
            Err(error) => Err(self.refused(&change, error).await),
        }
    }
}

//! [`Tags`] over the read model and the event stream.

use muninn_core::Uuid;
use muninn_core::event_store::{
    AppendError, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamVersion, StreamWrite,
};
use muninn_core::ids::UserId;
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use super::{SqliteTags, TagCodec, port_error};
use crate::application::{Filter, PageQuery, PortError, TagChange, Tags, WriteError};
use crate::domain::{Name, NameKey, Tag, TagEvent, TagId, TagKey, TagProfile, TagState};

const SELECT: &str = "SELECT tag_id, owner_id, name, archived, version FROM entries_tags";

/// A column that does not hold what the adapter wrote.
fn invalid(column: usize, error: impl Into<muninn_core::event_store::Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn uuid(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    let text: String = row.get(column)?;
    Uuid::parse_str(&text).map_err(|error| invalid(column, error))
}

fn tag(row: &Row<'_>) -> rusqlite::Result<Tag> {
    let name = Name::parse(&row.get::<_, String>(2)?).map_err(|error| invalid(2, error))?;
    let tag = Tag::new(name);
    if !row.get::<_, bool>(3)? {
        return Ok(tag);
    }
    let archived = tag.after(&TagEvent::Archived);
    archived.map_err(|error| invalid(3, error))
}

fn profile(row: &Row<'_>) -> rusqlite::Result<TagProfile> {
    let key = TagKey::new(UserId::from(uuid(row, 1)?), TagId::from(uuid(row, 0)?));
    let version = u64::try_from(row.get::<_, i64>(4)?).map_err(|error| invalid(4, error))?;
    let version = version.try_into().map_err(|error| invalid(4, error))?;
    Ok(TagProfile::new(key, tag(row)?, StreamVersion::new(version)))
}

fn select_by_id(connection: &Connection, tag_id: TagId) -> rusqlite::Result<Option<TagProfile>> {
    let query = format!("{SELECT} WHERE tag_id = ?1");
    let found = connection.query_row(&query, [tag_id.to_string()], profile);
    found.optional()
}

fn select_named(
    connection: &Connection,
    owner: UserId,
    name: &NameKey,
) -> rusqlite::Result<Option<TagProfile>> {
    let query = format!("{SELECT} WHERE owner_id = ?1 AND name_key = ?2");
    let row = params![owner.to_string(), name.as_str()];
    connection.query_row(&query, row, profile).optional()
}

const fn archived(filter: Filter) -> Option<bool> {
    match filter {
        Filter::All => None,
        Filter::Only(state) => Some(matches!(state, TagState::Archived)),
    }
}

fn select_page(
    connection: &Connection,
    owner: UserId,
    page: PageQuery,
) -> rusqlite::Result<Vec<TagProfile>> {
    let query = format!(
        "{SELECT} WHERE owner_id = ?1 AND (?2 IS NULL OR archived = ?2)
         AND (?3 IS NULL OR tag_id < ?3) ORDER BY tag_id DESC LIMIT ?4"
    );
    let row = params![
        owner.to_string(),
        archived(page.filter()),
        page.cursor().map(|tag_id| tag_id.to_string()),
        page.reach(),
    ];
    let mut statement = connection.prepare(&query)?;
    let tags = statement.query_map(row, profile)?;
    tags.collect()
}

const fn name_of(event: &TagEvent) -> Option<&Name> {
    match event {
        TagEvent::Created(name) | TagEvent::Renamed(name) => Some(name),
        TagEvent::Archived | TagEvent::Unarchived => None,
    }
}

impl SqliteTags {
    async fn read<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let done = self.store().call(move |connection| job(connection));
        done.await.map_err(port_error)
    }

    /// Why an append failed: the read model refuses a taken name.
    async fn refused(&self, change: &TagChange, error: AppendError) -> WriteError {
        use AppendError::{NotFound, VersionConflict};
        let new = change.expected() == ExpectedVersion::NoStream;
        match error {
            VersionConflict { .. } | NotFound if new => WriteError::IdTaken,
            VersionConflict { .. } => WriteError::Stale,
            other => self.unless_named(change, other).await,
        }
    }

    async fn unless_named(&self, change: &TagChange, error: AppendError) -> WriteError {
        let asked = name_of(change.event()).map(Name::key);
        let holder = match asked {
            Some(name) => self.named(change.key().owner(), &name).await,
            None => Ok(None),
        };
        let taken = holder.map(|tag| tag.is_some_and(|tag| tag.key() != change.key()));
        match taken {
            Ok(true) => WriteError::NameTaken,
            _ => port_error(error).into(),
        }
    }
}

impl Tags for SqliteTags {
    async fn by_id(&self, tag_id: TagId) -> Result<Option<TagProfile>, PortError> {
        self.read(move |connection| select_by_id(connection, tag_id))
            .await
    }

    async fn named(&self, owner: UserId, name: &NameKey) -> Result<Option<TagProfile>, PortError> {
        let name = name.clone();
        self.read(move |connection| select_named(connection, owner, &name))
            .await
    }

    async fn list(&self, owner: UserId, query: PageQuery) -> Result<Vec<TagProfile>, PortError> {
        self.read(move |connection| select_page(connection, owner, query))
            .await
    }

    async fn write(&self, change: TagChange) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.tag_id());
        let tags = self.store().events::<Tag, _>(TagCodec);
        match tags.append(stream, write).await {
            Ok(_) => Ok(()),
            Err(error) => Err(self.refused(&change, error).await),
        }
    }
}

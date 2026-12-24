//! [`InterestChoices`] over the event stream, which is the whole of what is kept.

use muninn_core::Uuid;
use muninn_core::event_store::{
    AppendError, Cause, EventStream as _, ExpectedVersion, LoadError, NonEmpty, StreamRef,
    StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_shared::store::Store;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};

use super::port_error;
use crate::application::{InterestChange, InterestChoices, PortError, WriteError};
use crate::domain::{InterestChoice, InterestEvent, InterestId, TagId};

/// The stored type of the choice.
pub const INTEREST_TAG_CHOSEN: &str = "entries.InterestTagChosen";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChosenV1 {
    #[serde(rename = "tagId")]
    tag_id: String,
}

/// The codec of the choice of the interest tag.
#[derive(Debug, Clone, Copy, Default)]
pub struct InterestCodec;

impl EventCodec<InterestEvent> for InterestCodec {
    fn encode(&self, event: &InterestEvent) -> Result<EncodedEvent, Cause> {
        let InterestEvent::TagChosen(tag) = event;
        let record = ChosenV1 {
            tag_id: tag.to_string(),
        };
        let json = serde_json::to_vec(&record)?;
        Ok(EncodedEvent::new(INTEREST_TAG_CHOSEN, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<InterestEvent, Cause> {
        let kind = (record.event_type(), record.schema_version());
        let known = kind == (INTEREST_TAG_CHOSEN, 1);
        known
            .then_some(())
            .ok_or("not a choice of the interest tag")?;
        let found: ChosenV1 = serde_json::from_slice(record.json())?;
        let tag = Uuid::parse_str(&found.tag_id)?;
        Ok(InterestEvent::TagChosen(TagId::from(tag)))
    }
}

/// The choices in the event store.
#[derive(Debug, Clone)]
pub struct SqliteInterest(Store);

impl SqliteInterest {
    /// Over `store`.
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self(store)
    }
}

fn stream(owner: UserId) -> StreamRef<InterestChoice> {
    StreamRef::new(owner, InterestId::from(Uuid::from(owner)))
}

fn refused(error: AppendError) -> WriteError {
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound => WriteError::IdTaken,
        other => port_error(other).into(),
    }
}

impl InterestChoices for SqliteInterest {
    async fn chosen(&self, owner: UserId) -> Result<Option<TagId>, PortError> {
        let events = self.0.events::<InterestChoice, _>(InterestCodec);
        let found = match events.load(stream(owner)).await {
            Ok(found) => found,
            Err(LoadError::NotFound) => return Ok(None),
            Err(error) => return Err(port_error(error)),
        };
        let choice = muninn_core::event_store::Aggregate::fold(&found.into_events());
        let choice: Option<InterestChoice> = choice.map_err(port_error)?;
        Ok(choice.map(InterestChoice::tag))
    }

    async fn choose(&self, change: InterestChange) -> Result<(), WriteError> {
        let events = self.0.events::<InterestChoice, _>(InterestCodec);
        let new = NonEmpty::new(change.event());
        let write = StreamWrite::new(ExpectedVersion::NoStream, new, change.context());
        let appended = events.append(stream(change.owner()), write).await;
        appended.map(drop).map_err(refused)
    }
}

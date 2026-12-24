//! Where each kind is stored, and the codec and read model the store knows it by.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent, StoredEvent};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::Transaction;

use super::{codec, read_model};
use crate::domain::{ItemEvent, ItemKind, PlaceKind, SourceKind, TagKind};

/// A kind as SQLite keeps it.
pub trait SqliteKind: ItemKind {
    /// Its table.
    const TABLE: &'static str;
    /// The id column of the table.
    const ID_COLUMN: &'static str;
    /// The stored types of its events: created, renamed, archived, unarchived, icon changed and color
    /// changed.
    const EVENTS: [&'static str; 6];
    /// The codec of its events.
    type Codec: EventCodec<ItemEvent> + Copy + Default + Send + Sync + 'static;
}

macro_rules! adapters {
    ($kind:ident, $codec:ident, $model:ident, $name:literal) => {
        /// The codec of the events of the kind.
        #[derive(Debug, Clone, Copy, Default)]
        pub struct $codec;

        impl EventCodec<ItemEvent> for $codec {
            fn encode(&self, event: &ItemEvent) -> Result<EncodedEvent, Cause> {
                codec::encode(<$kind as SqliteKind>::EVENTS, event)
            }

            fn decode(&self, record: RecordedEvent<'_>) -> Result<ItemEvent, Cause> {
                codec::decode(<$kind as SqliteKind>::EVENTS, record)
            }
        }

        /// The read model of the kind.
        #[derive(Debug, Clone, Copy, Default)]
        pub struct $model;

        impl ReadModel for $model {
            fn name(&self) -> &'static str {
                $name
            }

            fn revision(&self) -> u32 {
                3
            }

            fn event_types(&self) -> &'static [&'static str] {
                &<$kind as SqliteKind>::EVENTS
            }

            fn apply(
                &self,
                transaction: &Transaction<'_>,
                event: &StoredEvent,
            ) -> Result<(), Cause> {
                read_model::apply::<$kind>(transaction, event)
            }

            fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
                read_model::reset::<$kind>(transaction)
            }
        }
    };
}

impl SqliteKind for TagKind {
    const TABLE: &'static str = "entries_tags";
    const ID_COLUMN: &'static str = "tag_id";
    const EVENTS: [&'static str; 6] = [
        "entries.TagCreated",
        "entries.TagRenamed",
        "entries.TagArchived",
        "entries.TagUnarchived",
        "entries.TagIconChanged",
        "entries.TagColorChanged",
    ];
    type Codec = TagCodec;
}

impl SqliteKind for PlaceKind {
    const TABLE: &'static str = "entries_places";
    const ID_COLUMN: &'static str = "place_id";
    const EVENTS: [&'static str; 6] = [
        "entries.PlaceCreated",
        "entries.PlaceRenamed",
        "entries.PlaceArchived",
        "entries.PlaceUnarchived",
        "entries.PlaceIconChanged",
        "entries.PlaceColorChanged",
    ];
    type Codec = PlaceCodec;
}

impl SqliteKind for SourceKind {
    const TABLE: &'static str = "entries_sources";
    const ID_COLUMN: &'static str = "source_id";
    const EVENTS: [&'static str; 6] = [
        "entries.SourceCreated",
        "entries.SourceRenamed",
        "entries.SourceArchived",
        "entries.SourceUnarchived",
        "entries.SourceIconChanged",
        "entries.SourceColorChanged",
    ];
    type Codec = SourceCodec;
}

adapters!(TagKind, TagCodec, TagsReadModel, "entries.tags");
adapters!(PlaceKind, PlaceCodec, PlacesReadModel, "entries.places");
adapters!(SourceKind, SourceCodec, SourcesReadModel, "entries.sources");

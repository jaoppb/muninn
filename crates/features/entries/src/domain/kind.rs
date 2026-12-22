//! The kinds of named items. Each has its own id, streams and names.

use std::fmt;

use muninn_core::event_store::AggregateId;
use muninn_core::typed_id;

use super::{Item, ItemError, ItemEvent, ItemKey, ItemProfile, ItemState};

/// What tells one kind of item from another.
pub trait ItemKind: Copy + fmt::Debug + Eq + Send + Sync + 'static {
    /// The id of one item of this kind.
    type ItemId: AggregateId + Ord;

    /// The stored stream type. It never changes.
    const STREAM_TYPE: &'static str;
}

typed_id! {
    /// The id of a tag.
    TagId
    /// The id of a place.
    PlaceId
    /// The id of a source.
    SourceId
}

macro_rules! kind {
    ($(#[$meta:meta])+ $kind:ident, $id:ident, $stream:literal) => {
        $(#[$meta])+
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $kind;

        impl ItemKind for $kind {
            type ItemId = $id;

            const STREAM_TYPE: &'static str = $stream;
        }
    };
}

kind!(
    /// A free label on an entry.
    TagKind,
    TagId,
    "entries.tag"
);
kind!(
    /// Where an expense was made.
    PlaceKind,
    PlaceId,
    "entries.place"
);
kind!(
    /// Who paid an income.
    SourceKind,
    SourceId,
    "entries.source"
);

/// A tag as folded from its events.
pub type Tag = Item<TagKind>;
/// What happened to a tag.
pub type TagEvent = ItemEvent;
/// Whether a tag is offered for new entries.
pub type TagState = ItemState;
/// Why a tag refuses a change.
pub type TagError = ItemError;
/// One tag of one person.
pub type TagKey = ItemKey<TagKind>;
/// A tag as read back.
pub type TagProfile = ItemProfile<TagKind>;

/// A place as folded from its events.
pub type Place = Item<PlaceKind>;
/// What happened to a place.
pub type PlaceEvent = ItemEvent;
/// Whether a place is offered for new expenses.
pub type PlaceState = ItemState;
/// Why a place refuses a change.
pub type PlaceError = ItemError;
/// One place of one person.
pub type PlaceKey = ItemKey<PlaceKind>;
/// A place as read back.
pub type PlaceProfile = ItemProfile<PlaceKind>;

/// A source as folded from its events.
pub type Source = Item<SourceKind>;
/// What happened to a source.
pub type SourceEvent = ItemEvent;
/// Whether a source is offered for new incomes.
pub type SourceState = ItemState;
/// Why a source refuses a change.
pub type SourceError = ItemError;
/// One source of one person.
pub type SourceKey = ItemKey<SourceKind>;
/// A source as read back.
pub type SourceProfile = ItemProfile<SourceKind>;

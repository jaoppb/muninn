//! What a person's named items are (tags, places and sources), what happens to them and how
//! their names compare.

mod item;
mod kind;
mod name;
mod profile;

pub use item::{Item, ItemError, ItemEvent, ItemState};
pub use kind::{
    ItemKind, Place, PlaceError, PlaceEvent, PlaceId, PlaceKey, PlaceKind, PlaceProfile,
    PlaceState, Source, SourceError, SourceEvent, SourceId, SourceKey, SourceKind, SourceProfile,
    SourceState, Tag, TagError, TagEvent, TagId, TagKey, TagKind, TagProfile, TagState,
};
pub use name::{InvalidName, Name, NameKey};
pub use profile::{ItemKey, ItemProfile};

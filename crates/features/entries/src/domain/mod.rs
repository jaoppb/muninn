//! What a tag is, what happens to it and how names compare.

mod name;
mod profile;
mod tag;

pub use name::{InvalidName, Name, NameKey};
pub use profile::{TagId, TagKey, TagProfile};
pub use tag::{Tag, TagError, TagEvent, TagState};

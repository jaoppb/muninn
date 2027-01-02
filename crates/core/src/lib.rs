//! Muninn's shared kernel: the pure value objects and event-sourcing contracts every feature
//! slice builds on. It does no IO and depends on no other Muninn crate.

pub mod calendar;
pub mod color;
pub mod event_store;
pub mod icon;
pub mod ids;
pub mod locale;
pub mod look;
pub mod money;
pub mod occurrence;
pub mod ownership;
#[cfg(feature = "testing")]
pub mod testing;
pub mod text;

pub use uuid::Uuid;

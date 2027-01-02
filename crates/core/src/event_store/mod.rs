//! The event-sourcing contracts of `docs/event-store.md`. The port speaks domain events; codecs
//! and storage live in `muninn-shared`.

mod aggregate;
mod atomic;
mod context;
mod error;
mod non_empty;
mod port;
mod stream;
mod version;

pub use aggregate::{Aggregate, AggregateId};
pub use atomic::{AtomicAppend, AtomicError, AtomicWrite, Guard, Part, PartIndex};
pub use context::EventContext;
pub use error::{AppendError, Cause, LoadError};
pub use non_empty::NonEmpty;
pub use port::EventStream;
pub use stream::{LoadedStream, StreamRef, StreamWrite};
pub use version::{ExpectedVersion, StreamVersion};

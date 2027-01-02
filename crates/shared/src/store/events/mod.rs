//! The adapters of the event store: the SQLite one, the in-memory one and the record-level log.

mod append;
mod atomic;
mod batch;
mod codec;
mod head;
mod load;
mod log;
mod memory;
mod names;
mod record;
mod row;
mod sqlite;

use muninn_core::event_store::{AppendError, ExpectedVersion, NonEmpty, StreamVersion};

pub use codec::{EncodedEvent, EventCodec, RecordedEvent};
pub use log::{EventLog, LogError};
pub(in crate::store) use log::{Range, read};
pub use memory::{MemoryEventStream, MemoryStore};
pub use names::NameError;
pub use record::{Envelope, EventHeader, EventKind, StoredEvent, StoredPayload, StreamPosition};
pub use sqlite::{Accompanied, SqliteEventStream};

/// The position of a stream's head if `expected` holds, 0 for a stream yet to exist.
fn position_for(
    head: Option<StreamVersion>,
    expected: ExpectedVersion,
) -> Result<u64, AppendError> {
    match (head, expected) {
        (None, ExpectedVersion::NoStream) => Ok(0),
        (None, ExpectedVersion::Exact(_)) => Err(AppendError::NotFound),
        (Some(actual), ExpectedVersion::Exact(version)) if actual == version => {
            Ok(actual.get().get())
        }
        (Some(actual), _) => Err(AppendError::VersionConflict { expected, actual }),
    }
}

fn non_empty<T>(items: impl IntoIterator<Item = T>) -> Option<NonEmpty<T>> {
    let mut items = items.into_iter();
    let mut list = NonEmpty::new(items.next()?);
    list.extend(items);
    Some(list)
}

//! What both stores make of their streams.

use muninn_core::event_store::{
    Aggregate as _, AppendError, Cause, ExpectedVersion, LoadError, LoadedStream,
};

use crate::application::{PortError, WriteError};
use crate::domain::{Recurrence, RecurrenceKey, RecurrenceProfile};

/// The recurrence of `key` out of its stream, `None` when its owner has no such stream.
pub(super) fn profile(
    key: RecurrenceKey,
    loaded: Result<LoadedStream<Recurrence>, LoadError>,
    failed: impl Fn(Cause) -> PortError,
) -> Result<Option<RecurrenceProfile>, PortError> {
    let stream = match loaded {
        Ok(stream) => stream,
        Err(LoadError::NotFound) => return Ok(None),
        Err(error) => return Err(failed(error.into())),
    };
    let recurrence =
        Recurrence::fold(stream.events().iter()).map_err(|error| failed(error.into()))?;
    let version = stream.version();
    Ok(recurrence.map(|recurrence| RecurrenceProfile::new(key, recurrence, version)))
}

/// Why `error` stopped a write that expected `expected`. A new id in use, by anyone, is taken.
pub(super) fn refused(
    expected: ExpectedVersion,
    error: AppendError,
    failed: impl Fn(Cause) -> PortError,
) -> WriteError {
    let declaring = expected == ExpectedVersion::NoStream;
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound if declaring => {
            WriteError::IdTaken
        }
        AppendError::VersionConflict { .. } | AppendError::NotFound => WriteError::Stale,
        other => failed(other.into()).into(),
    }
}

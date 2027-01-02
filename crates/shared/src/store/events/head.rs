//! Where a stream is, for the checks of an append.

use muninn_core::event_store::{AppendError, StreamVersion};
use rusqlite::{OptionalExtension as _, Transaction, params};

use super::batch::Target;
use super::row::version_at;

struct Head {
    owner: String,
    version: StreamVersion,
}

/// The version of the stream, which must be the owner's if it exists.
pub(super) fn owned_head(
    transaction: &Transaction<'_>,
    target: Target,
) -> Result<Option<StreamVersion>, AppendError> {
    let head = head(transaction, target).map_err(|error| AppendError::Storage(error.into()))?;
    let owner = target.owner().to_string();
    if head.as_ref().is_some_and(|head| head.owner != owner) {
        return Err(AppendError::NotFound);
    }
    Ok(head.map(|head| head.version))
}

fn head(transaction: &Transaction<'_>, target: Target) -> rusqlite::Result<Option<Head>> {
    let query = "SELECT owner_id, version FROM events
                 WHERE stream_type = ?1 AND stream_id = ?2 ORDER BY version DESC LIMIT 1";
    let stream = params![target.stream_type(), target.stream_id().to_string()];
    let read = |row: &rusqlite::Row<'_>| {
        Ok(Head {
            owner: row.get(0)?,
            version: version_at(row, 1)?,
        })
    };
    transaction.query_row(query, stream, read).optional()
}

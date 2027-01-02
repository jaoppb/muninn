//! One append over several streams: one `BEGIN IMMEDIATE` transaction, all or nothing.

use std::collections::HashSet;

use muninn_core::event_store::{
    AppendError, AtomicAppend, AtomicError, AtomicWrite, Cause, Guard, Part, PartIndex,
};
use rusqlite::{Connection, Transaction};

use super::append::{Work, begin, write};
use super::batch::Target;
use super::head::owned_head;
use super::position_for;
use crate::store::Store;

fn storage(error: impl Into<Cause>) -> AtomicError {
    AtomicError::Storage(error.into())
}

/// The works of `write`, which must be this adapter's and each for another stream.
fn works(write: AtomicWrite) -> Result<Vec<Work>, AtomicError> {
    let staged = write.into_parts().into_iter();
    let works = staged.map(Part::into_staged::<Work>);
    let works = works.collect::<Option<Vec<_>>>();
    let works = works.ok_or_else(|| storage("a part was staged by another store"))?;
    let mut seen = HashSet::new();
    if works.iter().all(|work| seen.insert(work.target().key())) {
        return Ok(works);
    }
    Err(storage("two parts write the same stream"))
}

/// Refuses a guard whose stream is not the owner's or not where it says.
fn held(transaction: &Transaction<'_>, guard: Guard) -> Result<(), AppendError> {
    let target = Target::new(guard.stream_type(), guard.stream_id(), guard.owner());
    let head = owned_head(transaction, target)?;
    position_for(head, guard.expected()).map(drop)
}

struct Job {
    works: Vec<Work>,
    guards: Vec<Guard>,
}

fn append_all(connection: &mut Connection, store: &Store, job: Job) -> Result<(), AtomicError> {
    let transaction = begin(connection).map_err(storage)?;
    for guard in job.guards {
        held(&transaction, guard).map_err(|error| AtomicError::Guard { guard, error })?;
    }
    for (position, work) in job.works.into_iter().enumerate() {
        let index = PartIndex::new(position);
        write(&transaction, store, work).map_err(|error| AtomicError::Part { index, error })?;
    }
    transaction.commit().map_err(storage)
}

impl AtomicAppend for Store {
    async fn append(&self, write: AtomicWrite) -> Result<(), AtomicError> {
        let guards = write.guards().to_vec();
        let job = Job {
            works: works(write)?,
            guards,
        };
        let store = self.clone();
        let done = self
            .database()
            .call(move |connection| append_all(connection, &store, job));
        done.await.map_err(storage)?
    }
}

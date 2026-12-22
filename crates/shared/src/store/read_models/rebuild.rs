//! Reset and replay, all in one transaction.

use std::num::NonZeroU32;

use rusqlite::{Connection, Transaction, TransactionBehavior};

use super::apply::apply_one;
use super::check::{newest, record};
use super::{ReadModelError, ReadModels};
use crate::store::Store;
use crate::store::events::{Range, StoredEvent, StoredPayload, read};
use crate::store::keys::SecretKey;

/// How many events a replay holds in memory at once.
const BATCH: NonZeroU32 = NonZeroU32::MIN.saturating_add(499);

/// Which read models to rebuild.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// Every registered one.
    All,
    /// The one with this name.
    Named(String),
}

/// What a rebuild did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rebuilt {
    names: Vec<&'static str>,
    replayed: u64,
}

impl Rebuilt {
    /// The read models rebuilt.
    #[must_use]
    pub fn names(&self) -> &[&'static str] {
        &self.names
    }

    /// How many events were replayed; those of destroyed keys are not.
    #[must_use]
    pub const fn replayed(&self) -> u64 {
        self.replayed
    }
}

impl Store {
    /// Empties the selected read models and replays every event into them, in one transaction. The
    /// events of a destroyed key are skipped.
    ///
    /// # Errors
    ///
    /// For an unknown name, or when anything fails; nothing is changed then.
    pub async fn rebuild(&self, selection: &Selection) -> Result<Rebuilt, ReadModelError> {
        let selected = self.read_models().select(selection)?;
        let master = self.master().clone();
        let job = move |connection: &mut Connection| rebuild(connection, &master, &selected);
        self.database().call(job).await?
    }
}

fn rebuild(
    connection: &mut Connection,
    master: &SecretKey,
    selected: &ReadModels,
) -> Result<Rebuilt, ReadModelError> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    reset(&transaction, selected)?;
    let replayed = replay(&transaction, master, selected)?;
    let newest = newest(&transaction)?;
    for model in selected.iter() {
        record(&transaction, model, newest)?;
    }
    transaction.commit()?;
    Ok(Rebuilt {
        names: selected.names().collect(),
        replayed,
    })
}

fn reset(transaction: &Transaction<'_>, selected: &ReadModels) -> Result<(), ReadModelError> {
    selected.iter().try_for_each(|model| {
        model
            .reset(transaction)
            .map_err(|cause| ReadModelError::Model {
                name: model.name(),
                cause,
            })
    })
}

fn replay(
    transaction: &Transaction<'_>,
    master: &SecretKey,
    selected: &ReadModels,
) -> Result<u64, ReadModelError> {
    let (mut after, mut replayed) = (0, 0_u64);
    let mut events = read(transaction, master, Range::new(after, BATCH))?;
    while let Some(last) = events.last() {
        after = last.envelope().header().sequence();
        replayed = replayed.saturating_add(apply_readable(transaction, selected, &events)?);
        events = read(transaction, master, Range::new(after, BATCH))?;
    }
    Ok(replayed)
}

/// Applies the events whose key still exists and says how many there were.
fn apply_readable(
    transaction: &Transaction<'_>,
    selected: &ReadModels,
    events: &[StoredEvent],
) -> Result<u64, ReadModelError> {
    let mut applied = 0_u64;
    let readable = events
        .iter()
        .filter(|event| *event.payload() != StoredPayload::KeyDestroyed);
    for event in readable {
        apply_one(transaction, selected, event)?;
        applied = applied.saturating_add(1);
    }
    Ok(applied)
}

//! Applies what is pending, in one transaction, after checking that history was not rewritten.

use std::collections::HashMap;

use muninn_core::calendar::Instant;
use rusqlite::{Connection, Transaction, TransactionBehavior, params};
use sha2::{Digest as _, Sha256};

use super::{Migration, SliceMigrations};

const LEDGER: &str = "CREATE TABLE IF NOT EXISTS schema_migrations (
    slice      TEXT    NOT NULL,
    version    INTEGER NOT NULL,
    checksum   BLOB    NOT NULL,
    applied_at INTEGER NOT NULL,
    PRIMARY KEY (slice, version)
) STRICT";

/// Why the schema cannot be brought up to date. Nothing was changed.
#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    /// An applied step no longer reads as it did.
    #[error("migration {version} of `{slice}` was edited after it was applied")]
    Edited {
        /// The slice.
        slice: String,
        /// The step.
        version: u32,
    },
    /// The database has a step this binary does not know: it is newer than the binary.
    #[error("the database has an unknown migration {version} of `{slice}`")]
    Unknown {
        /// The slice.
        slice: String,
        /// The step.
        version: u32,
    },
    /// The steps of a slice are not numbered 1, 2, 3 in order.
    #[error("the migrations of `{0}` are not numbered from 1 in order")]
    Misnumbered(&'static str),
    /// SQLite refused.
    #[error("SQLite failed while migrating")]
    Sqlite(#[from] rusqlite::Error),
}

/// The recorded checksum of each applied slice and version.
type Applied = HashMap<StepKey, Vec<u8>>;

#[derive(PartialEq, Eq, Hash, PartialOrd, Ord)]
struct StepKey {
    slice: String,
    version: u32,
}

struct Pending {
    slice: &'static str,
    step: Migration,
}

/// Brings the database up to `slices`, recording each step at `now`.
///
/// # Errors
///
/// When an applied step was edited or is unknown, or a step fails.
pub fn migrate(
    connection: &mut Connection,
    slices: &[SliceMigrations],
    now: Instant,
) -> Result<(), MigrationError> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute_batch(LEDGER)?;
    let pending = pending(slices, applied(&transaction)?)?;
    for migration in &pending {
        apply(&transaction, migration, now)?;
    }
    Ok(transaction.commit()?)
}

fn applied(transaction: &Transaction<'_>) -> Result<Applied, rusqlite::Error> {
    let mut statement =
        transaction.prepare("SELECT slice, version, checksum FROM schema_migrations")?;
    let rows = statement.query_map([], |row| {
        let key = StepKey {
            slice: row.get(0)?,
            version: row.get(1)?,
        };
        Ok((key, row.get::<_, Vec<u8>>(2)?))
    })?;
    rows.collect()
}

fn pending(
    slices: &[SliceMigrations],
    mut applied: Applied,
) -> Result<Vec<Pending>, MigrationError> {
    let mut pending = Vec::new();
    for owner in slices {
        pending.extend(pending_of(owner, &mut applied)?);
    }
    let unknown = applied.into_keys().min();
    unknown.map_or(Ok(pending), |StepKey { slice, version }| {
        Err(MigrationError::Unknown { slice, version })
    })
}

fn pending_of(
    owner: &SliceMigrations,
    applied: &mut Applied,
) -> Result<Vec<Pending>, MigrationError> {
    let mut pending = Vec::new();
    for (expected, step) in (1..).zip(owner.migrations) {
        let step = numbered(owner.slice, step, expected)?;
        pending.extend(unapplied(owner.slice, step, applied)?);
    }
    Ok(pending)
}

fn numbered(
    slice: &'static str,
    step: &Migration,
    expected: u32,
) -> Result<Migration, MigrationError> {
    let in_order = (step.version == expected).then_some(*step);
    in_order.ok_or(MigrationError::Misnumbered(slice))
}

/// `step` if it still has to run, after checking that an applied one reads as it did.
fn unapplied(
    slice: &'static str,
    step: Migration,
    applied: &mut Applied,
) -> Result<Option<Pending>, MigrationError> {
    let key = StepKey {
        slice: slice.to_owned(),
        version: step.version,
    };
    let Some(checksum) = applied.remove(&key) else {
        return Ok(Some(Pending { slice, step }));
    };
    let unchanged = checksum == checksum_of(step.sql);
    unchanged
        .then_some(None)
        .ok_or_else(|| edited(slice, step.version))
}

fn edited(slice: &str, version: u32) -> MigrationError {
    MigrationError::Edited {
        slice: slice.to_owned(),
        version,
    }
}

fn apply(
    transaction: &Transaction<'_>,
    migration: &Pending,
    now: Instant,
) -> Result<(), rusqlite::Error> {
    let Pending { slice, step } = migration;
    transaction.execute_batch(step.sql)?;
    let checksum = checksum_of(step.sql);
    transaction.execute(
        "INSERT INTO schema_migrations (slice, version, checksum, applied_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![slice, step.version, checksum, now.unix_millis()],
    )?;
    Ok(())
}

fn checksum_of(sql: &str) -> Vec<u8> {
    Sha256::digest(sql.as_bytes()).to_vec()
}

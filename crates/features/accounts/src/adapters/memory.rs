//! The in-memory fake of [`Accounts`]: queries fold the in-memory events.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate as _, AppendError, Cause, EventStream as _, ExpectedVersion, LoadError, LoadedStream,
    NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_shared::store::events::MemoryEventStream;

use crate::application::{AccountChange, Accounts, PageQuery, PortError, WriteError};
use crate::domain::{AccountKey, AccountProfile, BankAccount, BankAccountId};

/// Accounts in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryAccounts {
    events: MemoryEventStream<BankAccount>,
    opened: Arc<Mutex<Vec<AccountKey>>>,
    archived: Arc<Mutex<HashMap<BankAccountId, Instant>>>,
}

impl fmt::Debug for MemoryAccounts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryAccounts")
    }
}

fn failed(error: impl Into<Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn profile(
    key: AccountKey,
    stream: LoadedStream<BankAccount>,
) -> Result<Option<AccountProfile>, PortError> {
    let version = stream.version();
    let events = stream.into_events();
    let account = BankAccount::fold(&events).map_err(failed)?;
    Ok(account.map(|account| AccountProfile::new(key, account, version)))
}

impl MemoryAccounts {
    fn opened(&self) -> MutexGuard<'_, Vec<AccountKey>> {
        self.opened.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn archived(&self) -> MutexGuard<'_, HashMap<BankAccountId, Instant>> {
        self.archived.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the time of the archiving, which the folded events do not carry.
    fn stamp(&self, change: &AccountChange) {
        let account_id = change.key().account_id();
        let mut archived = self.archived();
        let before = archived.remove(&account_id);
        let at = change.context().occurred_at();
        let since = change.event().archival(before, at);
        archived.extend(since.map(|since| (account_id, since)));
    }

    async fn folded(&self, key: AccountKey) -> Result<Option<AccountProfile>, PortError> {
        let stream = StreamRef::new(key.owner(), key.account_id());
        match self.events.load(stream).await {
            Err(LoadError::NotFound) => Ok(None),
            other => {
                let found = other
                    .map_err(failed)
                    .and_then(|stream| profile(key, stream))?;
                let since = self.archived().get(&key.account_id()).copied();
                Ok(found.map(|found| found.since(since)))
            }
        }
    }
}

fn refused(change: &AccountChange, error: AppendError) -> WriteError {
    let new = change.expected() == ExpectedVersion::NoStream;
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound if new => WriteError::IdTaken,
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => failed(other).into(),
    }
}

async fn folded_each(
    accounts: &MemoryAccounts,
    keys: Vec<AccountKey>,
) -> Result<Vec<AccountProfile>, PortError> {
    let mut found = Vec::new();
    for key in keys {
        found.extend(accounts.folded(key).await?);
    }
    Ok(found)
}

impl Accounts for MemoryAccounts {
    async fn by_id(&self, account_id: BankAccountId) -> Result<Option<AccountProfile>, PortError> {
        let key = self
            .opened()
            .iter()
            .find(|key| key.account_id() == account_id)
            .copied();
        match key {
            Some(key) => self.folded(key).await,
            None => Ok(None),
        }
    }

    async fn list(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> Result<Vec<AccountProfile>, PortError> {
        let mut keys = self.opened().clone();
        let after = query.cursor();
        keys.retain(|key| key.owner() == owner);
        keys.retain(|key| after.is_none_or(|last| key.account_id() < last));
        keys.sort_by_key(|key| Reverse(key.account_id()));
        keys.truncate(usize::try_from(query.reach()).unwrap_or(usize::MAX));
        folded_each(self, keys).await
    }

    async fn write(&self, change: AccountChange) -> Result<(), WriteError> {
        let key = change.key();
        let new = change.expected() == ExpectedVersion::NoStream;
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.account_id());
        let appended = self.events.append(stream, write).await;
        appended.map_err(|error| refused(&change, error))?;
        self.stamp(&change);
        new.then(|| self.opened().push(key));
        Ok(())
    }
}

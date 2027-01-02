//! The entries of another slice, faked: they append what confirming stages.

use std::future::Future;
use std::sync::{Arc, Mutex};

use muninn_core::event_store::{AtomicAppend as _, AtomicError, AtomicWrite, Part};
use muninn_recurrences::application::{ConfirmError, Entries, EntryDraft, PortError};
use muninn_recurrences::domain::EntryId;
use muninn_shared::store::Store;
use muninn_shared::store::events::MemoryStore;

use super::support::Outcome;

/// Where the recurrences under test are stored.
#[derive(Clone)]
pub(super) enum Appender {
    Memory(MemoryStore),
    Sqlite(Store),
}

impl Appender {
    async fn append(&self, write: AtomicWrite) -> Result<(), AtomicError> {
        match self {
            Self::Memory(store) => store.append(write).await,
            Self::Sqlite(store) => store.append(write).await,
        }
    }
}

/// Every entry registered, and whether the next one is refused.
#[derive(Clone)]
pub(super) struct Ledger {
    appender: Appender,
    drafts: Arc<Mutex<Vec<EntryDraft>>>,
    refusing: Arc<Mutex<Option<&'static str>>>,
}

fn refused(error: AtomicError) -> ConfirmError {
    match error {
        AtomicError::Part { .. } => ConfirmError::Stale,
        other => ConfirmError::Port(PortError::Failed(other.into())),
    }
}

fn accepted(ledger: &Ledger, entry: EntryId) -> Result<(), ConfirmError> {
    if let Some(reason) = ledger.refusing() {
        return Err(ConfirmError::Refused(reason.into()));
    }
    if ledger.has(entry) {
        return Err(ConfirmError::IdTaken);
    }
    Ok(())
}

async fn registered(ledger: Ledger, draft: EntryDraft, part: Part) -> Result<(), ConfirmError> {
    accepted(&ledger, draft.entry())?;
    let appended = ledger.appender.append(AtomicWrite::new(part)).await;
    appended.map_err(refused)?;
    ledger.keep(draft);
    Ok(())
}

impl Ledger {
    pub(super) fn over(appender: Appender) -> Self {
        Self {
            appender,
            drafts: Arc::default(),
            refusing: Arc::default(),
        }
    }

    fn refusing(&self) -> Option<&'static str> {
        *self.refusing.lock().unwrap()
    }

    fn keep(&self, draft: EntryDraft) {
        self.drafts.lock().unwrap().push(draft);
    }

    /// Whether an entry has this id, voided or not.
    fn has(&self, entry: EntryId) -> bool {
        let drafts = self.drafts.lock().unwrap();
        drafts.iter().any(|draft| draft.entry() == entry)
    }

    /// Refuses every entry from now on, as the rules of entries would.
    pub(super) fn refuse(&self) {
        *self.refusing.lock().unwrap() = Some("a closed statement");
    }

    /// Every entry registered, oldest first.
    pub(super) fn drafts(&self) -> Vec<EntryDraft> {
        self.drafts.lock().unwrap().clone()
    }

    /// Appends what voiding an entry stages, as the entries would with their own event.
    pub(super) async fn void(&self, part: Part) -> Outcome<()> {
        Ok(self.appender.append(AtomicWrite::new(part)).await?)
    }
}

impl Entries for Ledger {
    fn register(
        &self,
        draft: EntryDraft,
        occurrence: Part,
    ) -> impl Future<Output = Result<(), ConfirmError>> + Send {
        registered(self.clone(), draft, occurrence)
    }
}

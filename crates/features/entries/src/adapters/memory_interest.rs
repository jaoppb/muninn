//! The in-memory fake of [`InterestChoices`].

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::ids::UserId;

use crate::application::{InterestChange, InterestChoices, PortError, WriteError};
use crate::domain::{InterestEvent, TagId};

/// The choices in memory. Clones share them.
#[derive(Debug, Clone, Default)]
pub struct MemoryInterest(Arc<Mutex<HashMap<UserId, TagId>>>);

impl MemoryInterest {
    fn held(&self) -> MutexGuard<'_, HashMap<UserId, TagId>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl MemoryInterest {
    fn keep(&self, change: InterestChange) -> Result<(), WriteError> {
        let InterestEvent::TagChosen(tag) = change.event();
        let mut held = self.held();
        let free = !held.contains_key(&change.owner());
        free.then(|| held.insert(change.owner(), tag));
        drop(held);
        free.then_some(()).ok_or(WriteError::IdTaken)
    }
}

impl InterestChoices for MemoryInterest {
    fn chosen(
        &self,
        owner: UserId,
    ) -> impl Future<Output = Result<Option<TagId>, PortError>> + Send {
        ready(Ok(self.held().get(&owner).copied()))
    }

    fn choose(
        &self,
        change: InterestChange,
    ) -> impl Future<Output = Result<(), WriteError>> + Send {
        ready(self.keep(change))
    }
}

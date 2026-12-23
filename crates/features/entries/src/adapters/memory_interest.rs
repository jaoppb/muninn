//! The in-memory fake of [`InterestChoices`].

use std::collections::HashMap;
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

impl InterestChoices for MemoryInterest {
    async fn chosen(&self, owner: UserId) -> Result<Option<TagId>, PortError> {
        Ok(self.held().get(&owner).copied())
    }

    async fn choose(&self, change: InterestChange) -> Result<(), WriteError> {
        let InterestEvent::TagChosen(tag) = change.event();
        let mut held = self.held();
        if held.contains_key(&change.owner()) {
            return Err(WriteError::IdTaken);
        }
        held.insert(change.owner(), tag);
        Ok(())
    }
}

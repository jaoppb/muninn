//! A recurrence with who owns it and where its stream stands.

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;

use super::{Recurrence, RecurrenceKey};

/// A recurrence as read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurrenceProfile {
    key: RecurrenceKey,
    recurrence: Recurrence,
    version: StreamVersion,
}

impl RecurrenceProfile {
    /// `recurrence` of `key` at `version`.
    #[must_use]
    pub const fn new(key: RecurrenceKey, recurrence: Recurrence, version: StreamVersion) -> Self {
        Self {
            key,
            recurrence,
            version,
        }
    }

    /// Which one, and whose.
    #[must_use]
    pub const fn key(&self) -> RecurrenceKey {
        self.key
    }

    /// The recurrence.
    #[must_use]
    pub const fn recurrence(&self) -> &Recurrence {
        &self.recurrence
    }

    /// The version to expect on the next change.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

impl Owned for RecurrenceProfile {
    fn owner(&self) -> UserId {
        self.key.owner()
    }
}

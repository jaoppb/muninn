//! An entry as read back.

use muninn_core::calendar::Instant;
use muninn_core::event_store::StreamVersion;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;

use super::{Entry, EntryId, EntryKind};

/// One entry of one person: who is asking about which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryKey {
    owner: UserId,
    entry_id: EntryId,
}

impl EntryKey {
    /// The entry `entry_id`, as `owner` sees it.
    #[must_use]
    pub const fn new(owner: UserId, entry_id: EntryId) -> Self {
        Self { owner, entry_id }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The entry.
    #[must_use]
    pub const fn entry_id(&self) -> EntryId {
        self.entry_id
    }
}

/// An entry, whose it is and the version of its stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryProfile<K: EntryKind> {
    key: EntryKey,
    entry: Entry<K>,
    version: StreamVersion,
    voided_at: Option<Instant>,
}

impl<K: EntryKind> EntryProfile<K> {
    /// The entry `key` at `version`.
    #[must_use]
    pub const fn new(key: EntryKey, entry: Entry<K>, version: StreamVersion) -> Self {
        Self {
            key,
            entry,
            version,
            voided_at: None,
        }
    }

    /// The same entry, voided since `voided_at`.
    #[must_use]
    pub const fn since(mut self, voided_at: Option<Instant>) -> Self {
        self.voided_at = voided_at;
        self
    }

    /// When it was voided, `None` while it counts.
    #[must_use]
    pub const fn voided_at(&self) -> Option<Instant> {
        self.voided_at
    }

    /// Which entry, of whom.
    #[must_use]
    pub const fn key(&self) -> EntryKey {
        self.key
    }

    /// The entry itself.
    #[must_use]
    pub const fn entry(&self) -> &Entry<K> {
        &self.entry
    }

    /// The version of its stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

impl<K: EntryKind> Owned for EntryProfile<K> {
    fn owner(&self) -> UserId {
        self.key.owner()
    }
}

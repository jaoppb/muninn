//! A transfer as read back.

use muninn_core::calendar::Instant;
use muninn_core::event_store::StreamVersion;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;

use super::{Transfer, TransferId};

/// One transfer of one person: who is asking about which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferKey {
    owner: UserId,
    transfer_id: TransferId,
}

impl TransferKey {
    /// The transfer `transfer_id`, as `owner` sees it.
    #[must_use]
    pub const fn new(owner: UserId, transfer_id: TransferId) -> Self {
        Self { owner, transfer_id }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The transfer.
    #[must_use]
    pub const fn transfer_id(&self) -> TransferId {
        self.transfer_id
    }
}

/// A transfer, whose it is and the version of its stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferProfile {
    key: TransferKey,
    transfer: Transfer,
    version: StreamVersion,
    voided_at: Option<Instant>,
}

impl TransferProfile {
    /// The transfer `key` at `version`.
    #[must_use]
    pub const fn new(key: TransferKey, transfer: Transfer, version: StreamVersion) -> Self {
        Self {
            key,
            transfer,
            version,
            voided_at: None,
        }
    }

    /// The same transfer, voided since `voided_at`.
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

    /// Which transfer, of whom.
    #[must_use]
    pub const fn key(&self) -> TransferKey {
        self.key
    }

    /// The transfer itself.
    #[must_use]
    pub const fn transfer(&self) -> &Transfer {
        &self.transfer
    }

    /// The version of its stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

impl Owned for TransferProfile {
    fn owner(&self) -> UserId {
        self.key.owner()
    }
}

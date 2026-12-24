//! A bank as read back.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::StreamVersion;
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;
use muninn_core::typed_id;

use super::{Bank, BankName, BankState, KnownBank};

typed_id! {
    /// The id of a bank.
    BankId
}

/// One bank of one person: who is asking about which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BankKey {
    owner: UserId,
    bank_id: BankId,
}

impl BankKey {
    /// The bank `bank_id`, as `owner` sees it.
    #[must_use]
    pub const fn new(owner: UserId, bank_id: BankId) -> Self {
        Self { owner, bank_id }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The bank.
    #[must_use]
    pub const fn bank_id(&self) -> BankId {
        self.bank_id
    }
}

/// A bank, whose it is and the version of its stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankProfile {
    key: BankKey,
    bank: Bank,
    version: StreamVersion,
    archived_at: Option<Instant>,
}

impl BankProfile {
    /// The bank `key` at `version`.
    #[must_use]
    pub const fn new(key: BankKey, bank: Bank, version: StreamVersion) -> Self {
        Self {
            key,
            bank,
            version,
            archived_at: None,
        }
    }

    /// The same bank, archived since `archived_at`.
    #[must_use]
    pub const fn since(mut self, archived_at: Option<Instant>) -> Self {
        self.archived_at = archived_at;
        self
    }

    /// When it was archived, `None` while it is not.
    #[must_use]
    pub const fn archived_at(&self) -> Option<Instant> {
        self.archived_at
    }

    /// Which bank, of whom.
    #[must_use]
    pub const fn key(&self) -> BankKey {
        self.key
    }

    /// The bank itself.
    #[must_use]
    pub const fn bank(&self) -> &Bank {
        &self.bank
    }

    /// Its name.
    #[must_use]
    pub const fn name(&self) -> &BankName {
        self.bank.details().label().name()
    }

    /// Its icon.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.bank.details().label().icon()
    }

    /// Its color.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.bank.details().label().color()
    }

    /// The bank of the catalogue it was made from.
    #[must_use]
    pub const fn known(&self) -> Option<&'static KnownBank> {
        self.bank.details().known()
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn state(&self) -> BankState {
        self.bank.state()
    }

    /// The version of its stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

impl Owned for BankProfile {
    fn owner(&self) -> UserId {
        self.key.owner()
    }
}

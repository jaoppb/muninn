//! A bank account as read back.

use muninn_core::calendar::Instant;
use muninn_core::event_store::StreamVersion;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;
use muninn_core::typed_id;

use super::BankAccount;

typed_id! {
    /// The id of a bank account.
    BankAccountId
}

/// One account of one person: who is asking about which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountKey {
    owner: UserId,
    account_id: BankAccountId,
}

impl AccountKey {
    /// The account `account_id`, as `owner` sees it.
    #[must_use]
    pub const fn new(owner: UserId, account_id: BankAccountId) -> Self {
        Self { owner, account_id }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The account.
    #[must_use]
    pub const fn account_id(&self) -> BankAccountId {
        self.account_id
    }
}

/// An account, whose it is and the version of its stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountProfile {
    key: AccountKey,
    account: BankAccount,
    version: StreamVersion,
    archived_at: Option<Instant>,
}

impl AccountProfile {
    /// The account `key` at `version`.
    #[must_use]
    pub const fn new(key: AccountKey, account: BankAccount, version: StreamVersion) -> Self {
        Self {
            key,
            account,
            version,
            archived_at: None,
        }
    }

    /// The same account, archived since `archived_at`.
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

    /// Which account, of whom.
    #[must_use]
    pub const fn key(&self) -> AccountKey {
        self.key
    }

    /// The account itself.
    #[must_use]
    pub const fn account(&self) -> &BankAccount {
        &self.account
    }

    /// The version of its stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

impl Owned for AccountProfile {
    fn owner(&self) -> UserId {
        self.key.owner()
    }
}

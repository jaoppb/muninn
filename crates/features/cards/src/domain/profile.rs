//! A credit card as read back.

use muninn_core::calendar::Instant;
use muninn_core::event_store::StreamVersion;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;
use muninn_core::typed_id;

use super::CreditCard;

typed_id! {
    /// The id of a credit card.
    CreditCardId
}

/// One card of one person: who is asking about which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardKey {
    owner: UserId,
    card_id: CreditCardId,
}

impl CardKey {
    /// The card `card_id`, as `owner` sees it.
    #[must_use]
    pub const fn new(owner: UserId, card_id: CreditCardId) -> Self {
        Self { owner, card_id }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The card.
    #[must_use]
    pub const fn card_id(&self) -> CreditCardId {
        self.card_id
    }
}

/// A card, whose it is and the version of its stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardProfile {
    key: CardKey,
    card: CreditCard,
    version: StreamVersion,
    archived_at: Option<Instant>,
}

impl CardProfile {
    /// The card `key` at `version`.
    #[must_use]
    pub const fn new(key: CardKey, card: CreditCard, version: StreamVersion) -> Self {
        Self {
            key,
            card,
            version,
            archived_at: None,
        }
    }

    /// The same card, archived since `archived_at`.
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

    /// Which card, of whom.
    #[must_use]
    pub const fn key(&self) -> CardKey {
        self.key
    }

    /// The card itself.
    #[must_use]
    pub const fn card(&self) -> &CreditCard {
        &self.card
    }

    /// The version of its stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

impl Owned for CardProfile {
    fn owner(&self) -> UserId {
        self.key.owner()
    }
}

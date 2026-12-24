//! An item as read back.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::StreamVersion;
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;

use super::{Item, ItemKind, ItemState, Name, TagId, TagKind};

/// One item of one person: who is asking about which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemKey<K: ItemKind> {
    owner: UserId,
    item_id: K::ItemId,
}

impl<K: ItemKind> ItemKey<K> {
    /// The item `item_id`, as `owner` sees it.
    #[must_use]
    pub const fn new(owner: UserId, item_id: K::ItemId) -> Self {
        Self { owner, item_id }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The item.
    #[must_use]
    pub const fn item_id(&self) -> K::ItemId {
        self.item_id
    }
}

impl ItemKey<TagKind> {
    /// The tag.
    #[must_use]
    pub const fn tag_id(&self) -> TagId {
        self.item_id
    }
}

/// An item, whose it is and the version of its stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemProfile<K: ItemKind> {
    key: ItemKey<K>,
    item: Item<K>,
    version: StreamVersion,
    archived_at: Option<Instant>,
}

impl<K: ItemKind> ItemProfile<K> {
    /// The item `key` at `version`.
    #[must_use]
    pub const fn new(key: ItemKey<K>, item: Item<K>, version: StreamVersion) -> Self {
        Self {
            key,
            item,
            version,
            archived_at: None,
        }
    }

    /// The same item, archived since `archived_at`.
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

    /// Which item, of whom.
    #[must_use]
    pub const fn key(&self) -> ItemKey<K> {
        self.key
    }

    /// Its name.
    #[must_use]
    pub const fn name(&self) -> &Name {
        self.item.name()
    }

    /// Its icon.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.item.icon()
    }

    /// Its color.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.item.color()
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn state(&self) -> ItemState {
        self.item.state()
    }

    /// The version of its stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }

    /// The item itself.
    #[must_use]
    pub const fn item(&self) -> &Item<K> {
        &self.item
    }
}

impl<K: ItemKind> Owned for ItemProfile<K> {
    fn owner(&self) -> UserId {
        self.key.owner()
    }
}

//! A tag as read back.

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;
use muninn_core::typed_id;

use super::{Name, Tag, TagState};

typed_id! {
    /// The id of a tag.
    TagId
}

/// One tag of one person: who is asking about which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TagKey {
    owner: UserId,
    tag_id: TagId,
}

impl TagKey {
    /// The tag `tag_id`, as `owner` sees it.
    #[must_use]
    pub const fn new(owner: UserId, tag_id: TagId) -> Self {
        Self { owner, tag_id }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The tag.
    #[must_use]
    pub const fn tag_id(&self) -> TagId {
        self.tag_id
    }
}

/// A tag, whose it is and the version of its stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagProfile {
    key: TagKey,
    tag: Tag,
    version: StreamVersion,
}

impl TagProfile {
    /// The tag `key` at `version`.
    #[must_use]
    pub const fn new(key: TagKey, tag: Tag, version: StreamVersion) -> Self {
        Self { key, tag, version }
    }

    /// Which tag, of whom.
    #[must_use]
    pub const fn key(&self) -> TagKey {
        self.key
    }

    /// Its name.
    #[must_use]
    pub const fn name(&self) -> &Name {
        self.tag.name()
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn state(&self) -> TagState {
        self.tag.state()
    }

    /// The version of its stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }

    /// The tag itself.
    #[must_use]
    pub const fn tag(&self) -> &Tag {
        &self.tag
    }
}

impl Owned for TagProfile {
    fn owner(&self) -> UserId {
        self.key.owner()
    }
}

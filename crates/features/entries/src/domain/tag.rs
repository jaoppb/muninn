//! The tag aggregate.

use muninn_core::event_store::Aggregate;

use super::{Name, TagId};

/// Whether a tag is offered for new entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagState {
    /// It is.
    Active,
    /// It stays on old entries only. Its name stays taken.
    Archived,
}

/// What happened to a tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagEvent {
    /// The tag came to exist.
    Created(Name),
    /// It got another name.
    Renamed(Name),
    /// It stopped being offered.
    Archived,
    /// It is offered again.
    Unarchived,
}

/// A history that cannot be folded, or a change the state refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TagError {
    /// Something happened before the creation.
    #[error("the tag was never created")]
    Uncreated,
    /// A second creation.
    #[error("the tag already exists")]
    CreatedTwice,
    /// Archiving an archived tag.
    #[error("the tag is already archived")]
    AlreadyArchived,
    /// Unarchiving an active tag.
    #[error("the tag is not archived")]
    NotArchived,
}

impl TagState {
    /// The event that archives a tag in this state.
    ///
    /// # Errors
    ///
    /// [`TagError::AlreadyArchived`].
    pub const fn archive(self) -> Result<TagEvent, TagError> {
        match self {
            Self::Active => Ok(TagEvent::Archived),
            Self::Archived => Err(TagError::AlreadyArchived),
        }
    }

    /// The event that brings a tag in this state back.
    ///
    /// # Errors
    ///
    /// [`TagError::NotArchived`].
    pub const fn unarchive(self) -> Result<TagEvent, TagError> {
        match self {
            Self::Archived => Ok(TagEvent::Unarchived),
            Self::Active => Err(TagError::NotArchived),
        }
    }
}

/// A tag as folded from its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    name: Name,
    state: TagState,
}

impl Tag {
    /// A tag that was just created.
    #[must_use]
    pub const fn new(name: Name) -> Self {
        Self {
            name,
            state: TagState::Active,
        }
    }

    /// Its name.
    #[must_use]
    pub const fn name(&self) -> &Name {
        &self.name
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn state(&self) -> TagState {
        self.state
    }

    /// This tag after `event`.
    ///
    /// # Errors
    ///
    /// [`TagError`] when `event` cannot follow.
    pub fn after(self, event: &TagEvent) -> Result<Self, TagError> {
        let Self { name, state } = self;
        match event {
            TagEvent::Created(_) => Err(TagError::CreatedTwice),
            TagEvent::Renamed(renamed) => Ok(Self {
                name: renamed.clone(),
                state,
            }),
            TagEvent::Archived => state.archive().map(|_| Self {
                name,
                state: TagState::Archived,
            }),
            TagEvent::Unarchived => state.unarchive().map(|_| Self {
                name,
                state: TagState::Active,
            }),
        }
    }
}

impl Aggregate for Tag {
    type Identity = TagId;
    type Event = TagEvent;
    type Error = TagError;

    const STREAM_TYPE: &'static str = "entries.tag";

    fn apply(state: Option<Self>, event: &TagEvent) -> Result<Self, TagError> {
        match (state, event) {
            (None, TagEvent::Created(name)) => Ok(Self::new(name.clone())),
            (None, _) => Err(TagError::Uncreated),
            (Some(tag), _) => tag.after(event),
        }
    }
}

//! The aggregate of a named item, the same for every kind.

use std::marker::PhantomData;

use muninn_core::event_store::Aggregate;

use super::{ItemKind, Name};

/// Whether an item is offered for new entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemState {
    /// It is.
    Active,
    /// It stays on old entries only. Its name stays taken.
    Archived,
}

/// What happened to a tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemEvent {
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
pub enum ItemError {
    /// Something happened before the creation.
    #[error("it was never created")]
    Uncreated,
    /// A second creation.
    #[error("it already exists")]
    CreatedTwice,
    /// Archiving an archived item.
    #[error("it is already archived")]
    AlreadyArchived,
    /// Unarchiving an active item.
    #[error("it is not archived")]
    NotArchived,
}

impl ItemState {
    /// The event that archives an item in this state.
    ///
    /// # Errors
    ///
    /// [`ItemError::AlreadyArchived`].
    pub const fn archive(self) -> Result<ItemEvent, ItemError> {
        match self {
            Self::Active => Ok(ItemEvent::Archived),
            Self::Archived => Err(ItemError::AlreadyArchived),
        }
    }

    /// The event that brings an item in this state back.
    ///
    /// # Errors
    ///
    /// [`ItemError::NotArchived`].
    pub const fn unarchive(self) -> Result<ItemEvent, ItemError> {
        match self {
            Self::Archived => Ok(ItemEvent::Unarchived),
            Self::Active => Err(ItemError::NotArchived),
        }
    }
}

/// An item as folded from its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item<K> {
    name: Name,
    state: ItemState,
    kind: PhantomData<K>,
}

impl<K: ItemKind> Item<K> {
    /// An item that was just created.
    #[must_use]
    pub const fn new(name: Name) -> Self {
        Self {
            name,
            state: ItemState::Active,
            kind: PhantomData,
        }
    }

    /// Its name.
    #[must_use]
    pub const fn name(&self) -> &Name {
        &self.name
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn state(&self) -> ItemState {
        self.state
    }

    /// This item after `event`.
    ///
    /// # Errors
    ///
    /// [`ItemError`] when `event` cannot follow.
    pub fn after(self, event: &ItemEvent) -> Result<Self, ItemError> {
        let Self { name, state, kind } = self;
        match event {
            ItemEvent::Created(_) => Err(ItemError::CreatedTwice),
            ItemEvent::Renamed(renamed) => Ok(Self {
                name: renamed.clone(),
                state,
                kind,
            }),
            ItemEvent::Archived => state.archive().map(|_| Self {
                name,
                state: ItemState::Archived,
                kind,
            }),
            ItemEvent::Unarchived => state.unarchive().map(|_| Self {
                name,
                state: ItemState::Active,
                kind,
            }),
        }
    }
}

impl<K: ItemKind> Aggregate for Item<K> {
    type Identity = K::ItemId;
    type Event = ItemEvent;
    type Error = ItemError;

    const STREAM_TYPE: &'static str = K::STREAM_TYPE;

    fn apply(state: Option<Self>, event: &ItemEvent) -> Result<Self, ItemError> {
        match (state, event) {
            (None, ItemEvent::Created(name)) => Ok(Self::new(name.clone())),
            (None, _) => Err(ItemError::Uncreated),
            (Some(item), _) => item.after(event),
        }
    }
}

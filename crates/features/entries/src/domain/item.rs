//! The aggregate of a named item, the same for every kind.

use muninn_core::calendar::Instant;
use std::marker::PhantomData;

use muninn_core::color::Color;
use muninn_core::event_store::Aggregate;
use muninn_core::icon::Icon;

use super::{ItemKind, Label, Name};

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
    Created(Label),
    /// It got another name.
    Renamed(Name),
    /// It stopped being offered.
    Archived,
    /// It is offered again.
    Unarchived,
    /// It got another icon, or none.
    IconChanged(Option<Icon>),
    /// It got another color, or none.
    ColorChanged(Option<Color>),
}

impl ItemEvent {
    /// Since when an item is archived once this happened at `happened`, having been since `before`.
    #[must_use]
    pub const fn archival(&self, before: Option<Instant>, happened: Instant) -> Option<Instant> {
        match self {
            Self::Archived => Some(happened),
            Self::Unarchived => None,
            _ => before,
        }
    }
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
    fn archived(self) -> Result<Self, ItemError> {
        self.archive().map(|_| Self::Archived)
    }

    fn unarchived(self) -> Result<Self, ItemError> {
        self.unarchive().map(|_| Self::Active)
    }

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
    label: Label,
    state: ItemState,
    kind: PhantomData<K>,
}

impl<K: ItemKind> Item<K> {
    /// An item that was just created.
    #[must_use]
    pub fn new(label: impl Into<Label>) -> Self {
        Self {
            label: label.into(),
            state: ItemState::Active,
            kind: PhantomData,
        }
    }

    /// Its name.
    #[must_use]
    pub const fn name(&self) -> &Name {
        self.label.name()
    }

    /// Its icon, `None` when the default of the kind stands for it.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.label.icon()
    }

    /// Its color, `None` when it has none.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.label.color()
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
    pub fn after(mut self, event: &ItemEvent) -> Result<Self, ItemError> {
        match event {
            ItemEvent::Created(_) => return Err(ItemError::CreatedTwice),
            ItemEvent::Renamed(name) => self.label = self.label.renamed(name.clone()),
            ItemEvent::IconChanged(icon) => self.label = self.label.drawn(*icon),
            ItemEvent::ColorChanged(color) => self.label = self.label.tinted(*color),
            ItemEvent::Archived => self.state = self.state.archived()?,
            ItemEvent::Unarchived => self.state = self.state.unarchived()?,
        }
        Ok(self)
    }
}

impl<K: ItemKind> Aggregate for Item<K> {
    type Identity = K::ItemId;
    type Event = ItemEvent;
    type Error = ItemError;

    const STREAM_TYPE: &'static str = K::STREAM_TYPE;

    fn apply(state: Option<Self>, event: &ItemEvent) -> Result<Self, ItemError> {
        match (state, event) {
            (None, ItemEvent::Created(label)) => Ok(Self::new(label.clone())),
            (None, _) => Err(ItemError::Uncreated),
            (Some(item), _) => item.after(event),
        }
    }
}

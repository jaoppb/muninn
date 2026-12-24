//! The bank aggregate.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::Aggregate;
use muninn_core::icon::Icon;
use muninn_core::look::Look;

use super::{BankId, BankName, KnownBank};

/// Whether a bank is offered for new accounts and cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankState {
    /// It is.
    Active,
    /// It stays on what already uses it. Its name stays taken.
    Archived,
}

/// What a bank is shown by: its name and, maybe, an icon and a color.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankLabel {
    name: BankName,
    look: Look,
}

impl BankLabel {
    /// `name` drawn as `icon`, or as the default of a bank.
    #[must_use]
    pub fn new(name: BankName, icon: Option<Icon>) -> Self {
        Self {
            name,
            look: Look::default().drawn(icon),
        }
    }

    /// The same bank in `color`, or in none.
    #[must_use]
    pub const fn tinted(mut self, color: Option<Color>) -> Self {
        self.look = self.look.tinted(color);
        self
    }

    const fn redraw(&mut self, icon: Option<Icon>) {
        self.look = self.look.drawn(icon);
    }

    const fn retint(&mut self, color: Option<Color>) {
        self.look = self.look.tinted(color);
    }

    /// The name.
    #[must_use]
    pub const fn name(&self) -> &BankName {
        &self.name
    }

    /// The icon.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.look.icon()
    }

    /// The color.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.look.color()
    }

    /// The icon and the color.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.look
    }
}

/// What a bank was created as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankDetails {
    label: BankLabel,
    known: Option<&'static KnownBank>,
}

impl BankDetails {
    /// A bank labelled `label`, made from `known` unless the person typed it.
    #[must_use]
    pub const fn new(label: BankLabel, known: Option<&'static KnownBank>) -> Self {
        Self { label, known }
    }

    /// Its name and icon.
    #[must_use]
    pub const fn label(&self) -> &BankLabel {
        &self.label
    }

    /// The bank of the catalogue it was made from.
    #[must_use]
    pub const fn known(&self) -> Option<&'static KnownBank> {
        self.known
    }
}

/// What happened to a bank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BankEvent {
    /// The bank came to exist.
    Created(BankDetails),
    /// It got another name.
    Renamed(BankName),
    /// It stopped being offered.
    Archived,
    /// It is offered again.
    Unarchived,
    /// It got another icon, or none.
    IconChanged(Option<Icon>),
    /// It got another color, or none.
    ColorChanged(Option<Color>),
}

impl BankEvent {
    /// Since when a bank is archived once this happened at `happened`, having been since `before`.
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
pub enum BankError {
    /// Something happened before the creation.
    #[error("the bank was never created")]
    Uncreated,
    /// A second creation.
    #[error("the bank already exists")]
    CreatedTwice,
    /// Archiving an archived bank.
    #[error("the bank is already archived")]
    AlreadyArchived,
    /// Unarchiving an active bank.
    #[error("the bank is not archived")]
    NotArchived,
}

impl BankState {
    fn archived(self) -> Result<Self, BankError> {
        self.archive().map(|_| Self::Archived)
    }

    fn unarchived(self) -> Result<Self, BankError> {
        self.unarchive().map(|_| Self::Active)
    }

    /// The event that archives a bank in this state.
    ///
    /// # Errors
    ///
    /// [`BankError::AlreadyArchived`].
    pub const fn archive(self) -> Result<BankEvent, BankError> {
        match self {
            Self::Active => Ok(BankEvent::Archived),
            Self::Archived => Err(BankError::AlreadyArchived),
        }
    }

    /// The event that brings a bank in this state back.
    ///
    /// # Errors
    ///
    /// [`BankError::NotArchived`].
    pub const fn unarchive(self) -> Result<BankEvent, BankError> {
        match self {
            Self::Archived => Ok(BankEvent::Unarchived),
            Self::Active => Err(BankError::NotArchived),
        }
    }
}

/// A bank as folded from its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bank {
    details: BankDetails,
    state: BankState,
}

impl Bank {
    /// A bank that was just created.
    #[must_use]
    pub const fn new(details: BankDetails) -> Self {
        Self {
            details,
            state: BankState::Active,
        }
    }

    /// Its name, icon and origin.
    #[must_use]
    pub const fn details(&self) -> &BankDetails {
        &self.details
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn state(&self) -> BankState {
        self.state
    }

    /// This bank after `event`.
    ///
    /// # Errors
    ///
    /// [`BankError`] when `event` cannot follow.
    pub fn after(mut self, event: &BankEvent) -> Result<Self, BankError> {
        match event {
            BankEvent::Created(_) => return Err(BankError::CreatedTwice),
            BankEvent::Renamed(name) => self.details.label.name = name.clone(),
            BankEvent::IconChanged(icon) => self.details.label.redraw(*icon),
            BankEvent::ColorChanged(color) => self.details.label.retint(*color),
            BankEvent::Archived => self.state = self.state.archived()?,
            BankEvent::Unarchived => self.state = self.state.unarchived()?,
        }
        Ok(self)
    }
}

impl Aggregate for Bank {
    type Identity = BankId;
    type Event = BankEvent;
    type Error = BankError;

    const STREAM_TYPE: &'static str = "banks.bank";

    fn apply(state: Option<Self>, event: &BankEvent) -> Result<Self, BankError> {
        match (state, event) {
            (None, BankEvent::Created(details)) => Ok(Self::new(details.clone())),
            (None, _) => Err(BankError::Uncreated),
            (Some(bank), _) => bank.after(event),
        }
    }
}

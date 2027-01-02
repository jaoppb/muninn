//! The language and the theme a person chose for the app.

use std::convert::Infallible;

use muninn_core::event_store::{Aggregate, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::locale::Locale;

/// The colors the app is shown in.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Light.
    Light,
    /// Dark.
    Dark,
    /// What the device asks for.
    #[default]
    System,
}

impl Theme {
    /// The name it is stored and sent as.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    /// The theme of `name`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Light, Self::Dark, Self::System]
            .into_iter()
            .find(|theme| theme.name() == name)
    }
}

/// What a person chose. Each kind has a stream of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayEvent {
    /// They chose a language.
    LocaleChosen(Locale),
    /// They chose a theme.
    ThemeChosen(Theme),
}

/// A value a person chose, and the version of its stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pick<T> {
    value: T,
    version: StreamVersion,
}

impl<T: Copy> Pick<T> {
    /// `value`, chosen at `version`.
    #[must_use]
    pub const fn new(value: T, version: StreamVersion) -> Self {
        Self { value, version }
    }

    /// What they chose.
    #[must_use]
    pub const fn value(&self) -> T {
        self.value
    }

    /// The version of the stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

/// What a person chose about how the app looks and reads, `None` for never.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Display {
    locale: Option<Pick<Locale>>,
    theme: Option<Pick<Theme>>,
}

/// Whether `value` is what `pick` chose.
fn picked<T: Copy + PartialEq>(pick: Option<Pick<T>>, value: T) -> bool {
    pick.is_some_and(|pick| pick.value() == value)
}

impl Display {
    /// These picks.
    #[must_use]
    pub const fn new(locale: Option<Pick<Locale>>, theme: Option<Pick<Theme>>) -> Self {
        Self { locale, theme }
    }

    /// The language.
    #[must_use]
    pub const fn locale(&self) -> Option<Pick<Locale>> {
        self.locale
    }

    /// The theme.
    #[must_use]
    pub const fn theme(&self) -> Option<Pick<Theme>> {
        self.theme
    }

    /// The version of the stream `event` belongs to.
    #[must_use]
    pub fn version_of(&self, event: DisplayEvent) -> Option<StreamVersion> {
        match event {
            DisplayEvent::LocaleChosen(_) => self.locale.map(|pick| pick.version()),
            DisplayEvent::ThemeChosen(_) => self.theme.map(|pick| pick.version()),
        }
    }

    /// Whether what `event` chooses is chosen already.
    #[must_use]
    pub fn holds(&self, event: DisplayEvent) -> bool {
        match event {
            DisplayEvent::LocaleChosen(locale) => picked(self.locale, locale),
            DisplayEvent::ThemeChosen(theme) => picked(self.theme, theme),
        }
    }

    /// With `event` applied as the change that brought its stream to `version`.
    #[must_use]
    pub const fn with(mut self, event: DisplayEvent, version: StreamVersion) -> Self {
        match event {
            DisplayEvent::LocaleChosen(locale) => self.locale = Some(Pick::new(locale, version)),
            DisplayEvent::ThemeChosen(theme) => self.theme = Some(Pick::new(theme, version)),
        }
        self
    }
}

/// A person's language, folded from their events. The stream id is the person's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalePreference;

impl Aggregate for LocalePreference {
    type Identity = UserId;
    type Event = DisplayEvent;
    type Error = Infallible;

    const STREAM_TYPE: &'static str = "preferences.locale";

    fn apply(_state: Option<Self>, _event: &DisplayEvent) -> Result<Self, Infallible> {
        Ok(Self)
    }
}

/// A person's theme, folded from their events. The stream id is the person's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePreference;

impl Aggregate for ThemePreference {
    type Identity = UserId;
    type Event = DisplayEvent;
    type Error = Infallible;

    const STREAM_TYPE: &'static str = "preferences.theme";

    fn apply(_state: Option<Self>, _event: &DisplayEvent) -> Result<Self, Infallible> {
        Ok(Self)
    }
}

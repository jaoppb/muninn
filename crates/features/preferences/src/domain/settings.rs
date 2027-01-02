//! What a person's time zone is now.

use muninn_core::calendar::TimeZone;
use muninn_core::event_store::StreamVersion;

/// What the person chose, and the version of that choice.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Choice {
    zone: Option<TimeZone>,
    version: Option<StreamVersion>,
}

impl Choice {
    /// The choice `version` left.
    #[must_use]
    pub const fn new(zone: Option<TimeZone>, version: StreamVersion) -> Self {
        Self {
            zone,
            version: Some(version),
        }
    }

    /// The chosen zone, `None` for the server's default.
    #[must_use]
    pub const fn zone(&self) -> Option<&TimeZone> {
        self.zone.as_ref()
    }

    /// The version, `None` when the person never chose.
    #[must_use]
    pub const fn version(&self) -> Option<StreamVersion> {
        self.version
    }
}

/// A person's choice beside the server's default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneSettings {
    choice: Choice,
    default: TimeZone,
}

impl ZoneSettings {
    /// `choice` on a server whose default is `default`.
    #[must_use]
    pub const fn new(choice: Choice, default: TimeZone) -> Self {
        Self { choice, default }
    }

    /// What the person chose.
    #[must_use]
    pub const fn choice(&self) -> &Choice {
        &self.choice
    }

    /// The server's default.
    #[must_use]
    pub const fn default_zone(&self) -> &TimeZone {
        &self.default
    }

    /// The zone the person's days follow.
    #[must_use]
    pub fn effective(&self) -> &TimeZone {
        self.choice.zone().unwrap_or(&self.default)
    }
}

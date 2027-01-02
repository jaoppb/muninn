//! A person's preferences, answered on their own and inside the session.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::LocaleTag;

/// The colors the app is shown in.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ThemeTag {
    /// Light.
    Light,
    /// Dark.
    Dark,
    /// What the device asks for.
    System,
}

/// A person's language.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct LocalePreferenceResource {
    /// What the person chose, `null` before the first choice.
    #[schema(required = true)]
    chosen: Option<LocaleTag>,
    /// The language they are shown: the chosen one, or the one they registered with.
    effective: LocaleTag,
    /// 0 before the first choice.
    version: u64,
}

impl LocalePreferenceResource {
    /// The preference at `version`.
    #[must_use]
    pub const fn new(chosen: Option<LocaleTag>, effective: LocaleTag, version: u64) -> Self {
        Self {
            chosen,
            effective,
            version,
        }
    }

    /// The language the person is shown.
    #[must_use]
    pub const fn effective(&self) -> LocaleTag {
        self.effective
    }

    /// 0 before the first choice.
    #[must_use]
    pub const fn version(&self) -> u64 {
        self.version
    }
}

/// A person's theme.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct ThemePreferenceResource {
    /// What the person chose, `null` before the first choice.
    #[schema(required = true)]
    chosen: Option<ThemeTag>,
    /// The theme they are shown: the chosen one, or `system`.
    effective: ThemeTag,
    /// 0 before the first choice.
    version: u64,
}

impl ThemePreferenceResource {
    /// The preference at `version`.
    #[must_use]
    pub const fn new(chosen: Option<ThemeTag>, effective: ThemeTag, version: u64) -> Self {
        Self {
            chosen,
            effective,
            version,
        }
    }

    /// 0 before the first choice.
    #[must_use]
    pub const fn version(&self) -> u64 {
        self.version
    }
}

/// A person's time zone.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TimeZonePreferenceResource {
    /// What the person chose, `null` to follow the server's default.
    #[schema(required = true)]
    chosen: Option<String>,
    /// The server's default.
    default: String,
    /// The zone their days follow.
    effective: String,
    /// 0 before the first choice.
    version: u64,
}

impl TimeZonePreferenceResource {
    /// A preference never chosen, that follows `default` unless `chosen`.
    #[must_use]
    pub const fn new(chosen: Option<String>, default: String, effective: String) -> Self {
        Self {
            chosen,
            default,
            effective,
            version: 0,
        }
    }

    /// The preference after its change number `version`.
    #[must_use]
    pub fn after(self, version: u64) -> Self {
        Self { version, ..self }
    }

    /// 0 before the first choice.
    #[must_use]
    pub const fn version(&self) -> u64 {
        self.version
    }
}

/// Everything a person keeps about how the app behaves for them.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PreferencesResource {
    locale: LocalePreferenceResource,
    theme: ThemePreferenceResource,
    time_zone: TimeZonePreferenceResource,
}

impl PreferencesResource {
    /// The three preferences.
    #[must_use]
    pub const fn new(
        locale: LocalePreferenceResource,
        theme: ThemePreferenceResource,
        time_zone: TimeZonePreferenceResource,
    ) -> Self {
        Self {
            locale,
            theme,
            time_zone,
        }
    }

    /// The language.
    #[must_use]
    pub const fn locale(&self) -> LocalePreferenceResource {
        self.locale
    }

    /// A value that differs after any change of any preference: the three versions.
    #[must_use]
    pub fn revision(&self) -> String {
        format!(
            "{}.{}.{}",
            self.locale.version(),
            self.theme.version(),
            self.time_zone.version()
        )
    }
}

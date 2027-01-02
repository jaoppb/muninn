//! A time zone of the IANA database, from the copy built into the binary.

use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use jiff::tz::{self, TimeZoneDatabase};

use super::{CalendarDate, Instant};

/// The name is no time zone of the IANA database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("no such time zone")]
pub struct UnknownTimeZone;

/// A time zone of the IANA database, written as its name, like `America/Sao_Paulo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZone(tz::TimeZone);

impl TimeZone {
    /// Coordinated Universal Time.
    #[must_use]
    pub const fn utc() -> Self {
        Self(tz::TimeZone::UTC)
    }

    /// Every accepted name, aliases included, A to Z.
    #[must_use]
    pub fn names() -> Vec<String> {
        let database = TimeZoneDatabase::bundled();
        let found = database.available().map(|name| name.as_str().to_owned());
        let mut names: Vec<String> = found.filter(|name| Self::from_str(name).is_ok()).collect();
        names.sort_unstable();
        names
    }

    /// The name, as the database spells it.
    #[must_use]
    pub fn name(&self) -> &str {
        self.0.iana_name().unwrap_or("UTC")
    }

    /// The day it is here at `instant`. An instant outside the calendar is on 1970-01-01.
    #[must_use]
    pub fn date_at(&self, instant: Instant) -> CalendarDate {
        Timestamp::from_millisecond(instant.unix_millis())
            .ok()
            .and_then(|found| CalendarDate::within(self.0.to_datetime(found).date()))
            .unwrap_or_else(CalendarDate::epoch)
    }
}

/// Reads a name whatever its ASCII case. `Etc/Unknown` is no zone.
impl FromStr for TimeZone {
    type Err = UnknownTimeZone;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let found = TimeZoneDatabase::bundled().get(name);
        let zone = found.ok().filter(|zone| zone.iana_name().is_some());
        zone.filter(|zone| !zone.is_unknown())
            .map(Self)
            .ok_or(UnknownTimeZone)
    }
}

impl fmt::Display for TimeZone {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

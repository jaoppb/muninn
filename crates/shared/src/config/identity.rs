//! Who may register, and the time zone people start with.

use muninn_core::calendar::TimeZone;

use super::error::InvalidValue;
use super::source::Source;

/// Whether people other than the first may register themselves (`MUNINN_REGISTRATION`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Registration {
    /// Only the operator creates users.
    #[default]
    Closed,
    /// Anyone who reaches the server can register.
    Open,
}

/// The zone of whoever chose none (`MUNINN_TIME_ZONE`), UTC when unset.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DefaultZone(TimeZone);

impl Default for DefaultZone {
    fn default() -> Self {
        Self(TimeZone::utc())
    }
}

/// Settings of users and sign-in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IdentityConfig {
    registration: Registration,
    time_zone: DefaultZone,
}

impl IdentityConfig {
    pub(super) fn read(source: &mut Source<'_>) -> Option<Self> {
        let registration = source.optional("MUNINN_REGISTRATION", parse);
        let time_zone = source.optional("MUNINN_TIME_ZONE", parse_zone);
        Some(Self {
            registration: registration?,
            time_zone: time_zone?,
        })
    }

    /// The registration mode.
    #[must_use]
    pub const fn registration(&self) -> Registration {
        self.registration
    }

    /// The server's default time zone.
    #[must_use]
    pub const fn time_zone(&self) -> &TimeZone {
        &self.time_zone.0
    }
}

fn parse(value: &str) -> Result<Registration, InvalidValue> {
    match value {
        "closed" => Ok(Registration::Closed),
        "open" => Ok(Registration::Open),
        _ => Err(InvalidValue::Registration),
    }
}

fn parse_zone(value: &str) -> Result<DefaultZone, InvalidValue> {
    let zone = value.parse().map(DefaultZone);
    zone.map_err(|_| InvalidValue::TimeZone)
}

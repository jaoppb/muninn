//! The event-sourced choice of one person.

use std::convert::Infallible;

use muninn_core::calendar::TimeZone;
use muninn_core::event_store::Aggregate;
use muninn_core::ids::UserId;

/// Something that happened to a person's time zone choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreferenceEvent {
    /// The person chose a time zone.
    TimeZoneChosen(TimeZone),
    /// The person went back to the server's default.
    TimeZoneCleared,
}

impl PreferenceEvent {
    /// The zone it leaves the person with, `None` for the server's default.
    #[must_use]
    pub const fn zone(&self) -> Option<&TimeZone> {
        match self {
            Self::TimeZoneChosen(zone) => Some(zone),
            Self::TimeZoneCleared => None,
        }
    }
}

/// The time zone choice of one person. The stream has the person's id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZonePreference {
    chosen: Option<TimeZone>,
}

impl Aggregate for TimeZonePreference {
    type Identity = UserId;
    type Event = PreferenceEvent;
    type Error = Infallible;

    const STREAM_TYPE: &'static str = "preferences.time_zone";

    fn apply(_: Option<Self>, event: &PreferenceEvent) -> Result<Self, Infallible> {
        let chosen = event.zone().cloned();
        Ok(Self { chosen })
    }
}

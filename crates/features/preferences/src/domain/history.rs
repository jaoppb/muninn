//! Which day it is for a person: the latest day they have reached under any zone that applied to
//! them, so a change of zone never takes a day back.

use muninn_core::calendar::{CalendarDate, Instant, TimeZone};

/// The server's default zone, from `at` on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultChange {
    moment: Instant,
    zone: TimeZone,
}

impl DefaultChange {
    /// `zone` as the default from `at` on.
    #[must_use]
    pub const fn new(moment: Instant, zone: TimeZone) -> Self {
        Self { moment, zone }
    }

    /// When it took effect.
    #[must_use]
    pub const fn moment(&self) -> Instant {
        self.moment
    }

    /// The default.
    #[must_use]
    pub const fn zone(&self) -> &TimeZone {
        &self.zone
    }
}

/// A person's choice, from `at` on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceChange {
    moment: Instant,
    zone: Option<TimeZone>,
}

impl ChoiceChange {
    /// `zone`, or the server's default for `None`, from `at` on.
    #[must_use]
    pub const fn new(moment: Instant, zone: Option<TimeZone>) -> Self {
        Self { moment, zone }
    }

    /// When the person chose.
    #[must_use]
    pub const fn moment(&self) -> Instant {
        self.moment
    }

    /// What they chose.
    #[must_use]
    pub const fn zone(&self) -> Option<&TimeZone> {
        self.zone.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Change {
    Default(DefaultChange),
    Choice(ChoiceChange),
}

impl Change {
    const fn moment(&self) -> Instant {
        match self {
            Self::Default(change) => change.moment,
            Self::Choice(change) => change.moment,
        }
    }
}

/// The zone in force while replaying, and the latest day seen.
struct Replay<'a> {
    chosen: Option<&'a TimeZone>,
    default: TimeZone,
    reached: Option<CalendarDate>,
}

impl<'a> Replay<'a> {
    const fn start() -> Self {
        Self {
            chosen: None,
            default: TimeZone::utc(),
            reached: None,
        }
    }

    /// The day at `instant` in the zone in force, or a later one already reached.
    fn day(&self, instant: Instant) -> CalendarDate {
        let today = self.chosen.unwrap_or(&self.default).date_at(instant);
        self.reached.map_or(today, |reached| reached.max(today))
    }

    fn applied(mut self, change: &'a Change) -> Self {
        self.reached = Some(self.day(change.moment()));
        match change {
            Change::Default(change) => self.default = change.zone.clone(),
            Change::Choice(change) => self.chosen = change.zone(),
        }
        self
    }
}

/// Every zone that has applied to a person, oldest first. Before the first change it is UTC.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ZoneHistory {
    changes: Vec<Change>,
}

impl ZoneHistory {
    /// The server's defaults and the person's choices.
    #[must_use]
    pub fn new(defaults: Vec<DefaultChange>, choices: Vec<ChoiceChange>) -> Self {
        let defaults = defaults.into_iter().map(Change::Default);
        let choices = choices.into_iter().map(Change::Choice);
        let mut changes: Vec<Change> = defaults.chain(choices).collect();
        changes.sort_by_key(Change::moment);
        Self { changes }
    }

    /// The day it is for the person at `now`.
    #[must_use]
    pub fn day_at(&self, now: Instant) -> CalendarDate {
        let replay = self.changes.iter().fold(Replay::start(), Replay::applied);
        replay.day(now)
    }
}

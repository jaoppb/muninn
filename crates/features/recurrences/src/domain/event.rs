//! What happens to a recurrence.

use muninn_core::calendar::CalendarDate;

use super::{Plan, Span, Version};

/// Something that happened to a recurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecurrenceEvent {
    /// A person declared it. The span starts on the day they chose.
    Declared {
        /// The rule and what it registers.
        version: Version,
        /// The person's day when they declared it.
        day: CalendarDate,
    },
    /// Its values and rule were replaced from a day on.
    Edited(Version),
    /// It stopped giving dates from this day on, until it is resumed.
    Paused(CalendarDate),
    /// It gives dates again from this day on.
    Resumed(CalendarDate),
    /// It gives no dates from this day on, for good.
    Ended(CalendarDate),
}

impl RecurrenceEvent {
    /// The declaration of `plan` over `span` on the day `on`.
    #[must_use]
    pub const fn declared(span: Span, plan: Plan, day: CalendarDate) -> Self {
        Self::Declared {
            version: Version::new(span, plan),
            day,
        }
    }
}

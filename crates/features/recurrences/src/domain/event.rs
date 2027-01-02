//! What happens to a recurrence.

use muninn_core::calendar::CalendarDate;

use super::{Adjustment, EntryId, Occurrence, Period, Plan, Reach, Span, Version};

/// Something that happened to a recurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecurrenceEvent {
    /// A person declared it. The span starts on the day they chose.
    Declared {
        /// The rule and what it registers.
        version: Version,
        /// The person's day when they declared it.
        day: CalendarDate,
        /// Whether the dates before that day are occurrences.
        reach: Reach,
    },
    /// Its values and rule were replaced from a day on.
    Edited(Version),
    /// It stopped giving dates from this day on, until it is resumed.
    Paused(CalendarDate),
    /// It gives dates again from this day on.
    Resumed(CalendarDate),
    /// It gives no dates from this day on, for good.
    Ended(CalendarDate),
    /// An entry confirmed the occurrence, on the date given here.
    OccurrenceConfirmed {
        /// Which occurrence, and the date of the entry.
        occurrence: Occurrence,
        /// The entry.
        entry: EntryId,
    },
    /// The entry that confirmed the occurrence was voided: it is pending again.
    OccurrenceEntryVoided {
        /// Which occurrence.
        period: Period,
        /// The voided entry.
        entry: EntryId,
    },
    /// A person gave the occurrence a value, a date or both of its own.
    OccurrenceAdjusted {
        /// Which occurrence.
        period: Period,
        /// What it has instead of the scheduled value and date.
        adjustment: Adjustment,
    },
    /// The occurrence of this week or month follows its recurrence again.
    OccurrenceAdjustmentRemoved(Period),
    /// A person skipped these occurrences, each on the date it had.
    OccurrencesSkipped(Vec<Occurrence>),
    /// A person took back the skip of an occurrence.
    OccurrenceSkipUndone {
        /// Which occurrence.
        period: Period,
        /// The person's day when they took it back.
        day: CalendarDate,
    },
}

impl RecurrenceEvent {
    /// The declaration of `plan` over `span` on the day `day`, with occurrences only from that
    /// day on.
    #[must_use]
    pub const fn declared(span: Span, plan: Plan, day: CalendarDate) -> Self {
        Self::Declared {
            version: Version::new(span, plan),
            day,
            reach: Reach::FromToday,
        }
    }

    /// The same declaration with the dates `reach` says are occurrences.
    #[must_use]
    pub fn reaching(self, reach: Reach) -> Self {
        match self {
            Self::Declared { version, day, .. } => Self::Declared {
                version,
                day,
                reach,
            },
            other => other,
        }
    }
}

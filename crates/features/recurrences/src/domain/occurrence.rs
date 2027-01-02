//! One occurrence of a recurrence: what a person changed of it and where it stands.

use muninn_core::calendar::CalendarDate;
use muninn_core::occurrence::{Confirmation, Refusal, Standing};

use super::{Amount, EntryId, Occurrence, Period};

/// Whether the dates before the day of declaring are occurrences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Reach {
    /// Every date from the start on, so the past ones are overdue at once.
    FromStart,
    /// Only the dates from the day of declaring on.
    #[default]
    FromToday,
}

/// What happens to the overdue occurrences of a recurrence that is paused or ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overdue {
    /// They are skipped.
    Skip,
    /// They stay pending.
    Keep,
}

/// The value, the date or both that a person gave one occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adjustment {
    amount: Option<Amount>,
    date: Option<CalendarDate>,
}

impl Adjustment {
    /// `amount` and `date` instead of the scheduled ones, `None` when it changes neither.
    #[must_use]
    pub fn new(amount: Option<Amount>, date: Option<CalendarDate>) -> Option<Self> {
        let changes = amount.is_some() || date.is_some();
        changes.then_some(Self { amount, date })
    }

    /// The value, when it was changed.
    #[must_use]
    pub const fn amount(self) -> Option<Amount> {
        self.amount
    }

    /// The date, when it was changed.
    #[must_use]
    pub const fn date(self) -> Option<CalendarDate> {
        self.date
    }
}

/// What a recurrence keeps about one of its occurrences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::domain) struct Record {
    standing: Standing<EntryId>,
    adjustment: Option<Adjustment>,
    settled: Option<CalendarDate>,
}

impl Record {
    /// Confirmed by `entry` on `date`.
    pub(in crate::domain) fn confirmed(
        self,
        entry: EntryId,
        date: CalendarDate,
    ) -> Result<Self, Refusal> {
        let standing = match self.standing.confirm(entry)? {
            Confirmation::New(standing) => standing,
            Confirmation::Repeated => self.standing,
        };
        Ok(self.settled_as(standing, Some(date)))
    }

    /// Pending again, after `entry` was voided.
    pub(in crate::domain) fn voided(self, entry: EntryId) -> Result<Self, Refusal> {
        let standing = self.standing.void(entry)?;
        Ok(self.settled_as(standing, None))
    }

    /// Skipped, keeping the date it had.
    pub(in crate::domain) fn skipped(self, date: CalendarDate) -> Result<Self, Refusal> {
        let standing = self.standing.skip()?;
        Ok(self.settled_as(standing, Some(date)))
    }

    /// Pending again, after a skip.
    pub(in crate::domain) fn unskipped(self) -> Result<Self, Refusal> {
        let standing = self.standing.undo_skip()?;
        Ok(self.settled_as(standing, None))
    }

    /// With `adjustment` instead of the one it had.
    pub(in crate::domain) fn adjusted(
        mut self,
        adjustment: Option<Adjustment>,
    ) -> Result<Self, Refusal> {
        self.standing.adjustable()?;
        self.adjustment = adjustment;
        Ok(self)
    }

    const fn settled_as(mut self, standing: Standing<EntryId>, date: Option<CalendarDate>) -> Self {
        self.standing = standing;
        self.settled = date;
        self
    }

    pub(in crate::domain) const fn settled(self) -> Option<CalendarDate> {
        self.settled
    }

    pub(in crate::domain) const fn standing(self) -> Standing<EntryId> {
        self.standing
    }
}

/// An occurrence with what its recurrence keeps about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    scheduled: Occurrence,
    record: Record,
}

impl Kept {
    pub(in crate::domain) const fn new(scheduled: Occurrence, record: Record) -> Self {
        Self { scheduled, record }
    }

    /// The week or month that says which occurrence it is.
    #[must_use]
    pub const fn period(&self) -> Period {
        self.scheduled.period()
    }

    /// The date the rule gives it.
    #[must_use]
    pub const fn scheduled(&self) -> CalendarDate {
        self.scheduled.date()
    }

    /// The date that counts: the one it was confirmed or skipped with, else the adjusted one,
    /// else the scheduled one.
    #[must_use]
    pub fn date(&self) -> CalendarDate {
        let adjusted = self.record.adjustment.and_then(Adjustment::date);
        let chosen = self.record.settled.or(adjusted);
        chosen.unwrap_or_else(|| self.scheduled.date())
    }

    /// Whether it is pending, confirmed or skipped, and whether it ever had an entry.
    #[must_use]
    pub const fn standing(&self) -> Standing<EntryId> {
        self.record.standing
    }

    /// What the person changed of it.
    #[must_use]
    pub const fn adjustment(&self) -> Option<Adjustment> {
        self.record.adjustment
    }

    /// Whether it is pending with its date before `today`.
    #[must_use]
    pub fn is_overdue(&self, today: CalendarDate) -> bool {
        self.record.standing.is_overdue(self.date(), today)
    }
}

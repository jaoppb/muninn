//! What a recurrence refuses.

use muninn_core::occurrence::Refusal;

/// A history that cannot be folded, or a change the recurrence refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RecurrenceError {
    /// Something happened before the declaration.
    #[error("it was never declared")]
    Undeclared,
    /// A second declaration.
    #[error("it already exists")]
    DeclaredTwice,
    /// A change to an ended one.
    #[error("it has ended")]
    Ended,
    /// Pausing a paused one.
    #[error("it is already paused")]
    AlreadyPaused,
    /// Resuming one that is not paused.
    #[error("it is not paused")]
    NotPaused,
    /// An edit from a day before the start.
    #[error("it had not started on that day")]
    BeforeStart,
    /// An expense turned into an income, or the other way around.
    #[error("it cannot change between expense and income")]
    FlowChanged,
    /// Keeping the rhythm while switching between weeks and months.
    #[error("weeks and months have no rhythm in common")]
    NoRhythmToKeep,
    /// A rule that has no date left on the calendar.
    #[error("the rule gives no date")]
    NoDate,
    /// A week or month the recurrence gives no occurrence.
    #[error("it has no such occurrence")]
    NoOccurrence,
    /// A change to an occurrence an entry confirms.
    #[error("the occurrence is confirmed")]
    OccurrenceConfirmed,
    /// A change to a skipped occurrence.
    #[error("the occurrence is skipped")]
    OccurrenceSkipped,
    /// Taking back a skip that is not there.
    #[error("the occurrence is not skipped")]
    OccurrenceNotSkipped,
    /// Voiding an entry that does not confirm the occurrence.
    #[error("that entry does not confirm the occurrence")]
    OccurrenceNotConfirmed,
    /// Pausing or ending with overdue occurrences, without saying what happens to them.
    #[error("it has overdue occurrences to skip or keep")]
    OverdueChoiceRequired,
    /// A value for an occurrence in another currency than its recurrence's.
    #[error("the value is in another currency")]
    AdjustedCurrency,
}

impl From<Refusal> for RecurrenceError {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Confirmed => Self::OccurrenceConfirmed,
            Refusal::Skipped => Self::OccurrenceSkipped,
            Refusal::NotSkipped => Self::OccurrenceNotSkipped,
            Refusal::NotConfirmed => Self::OccurrenceNotConfirmed,
        }
    }
}

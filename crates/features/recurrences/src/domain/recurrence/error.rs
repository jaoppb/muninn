//! What a recurrence refuses.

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
}

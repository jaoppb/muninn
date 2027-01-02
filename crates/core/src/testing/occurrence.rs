//! The rules every kind of occurrence keeps, whatever slice stores it: the dates of a
//! recurrence, the payments of a loan.

use std::fmt::Debug;

use crate::occurrence::{Refusal, Standing};

/// One pending occurrence of a slice, and the changes a person can ask of it.
pub trait Subject {
    /// What names an entry.
    type Entry: Copy + PartialEq + Debug;

    /// The id of an entry not used yet.
    fn entry(&mut self) -> Self::Entry;

    /// Where the occurrence stands.
    fn standing(&self) -> Standing<Self::Entry>;

    /// Confirms it with `entry`.
    ///
    /// # Errors
    ///
    /// The refusal of the occurrence.
    fn confirm(&mut self, entry: Self::Entry) -> Result<(), Refusal>;

    /// Tells it that `entry` was voided.
    ///
    /// # Errors
    ///
    /// The refusal of the occurrence.
    fn void(&mut self, entry: Self::Entry) -> Result<(), Refusal>;

    /// Skips it.
    ///
    /// # Errors
    ///
    /// The refusal of the occurrence.
    fn skip(&mut self) -> Result<(), Refusal>;

    /// Undoes its skip.
    ///
    /// # Errors
    ///
    /// The refusal of the occurrence.
    fn undo_skip(&mut self) -> Result<(), Refusal>;

    /// Adjusts its value or date.
    ///
    /// # Errors
    ///
    /// The refusal of the occurrence.
    fn adjust(&mut self) -> Result<(), Refusal>;
}

/// The rule a slice breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Broken {
    /// A new occurrence must be pending and never have had an entry.
    #[error("a new occurrence is not pending")]
    NotPendingAtFirst,
    /// Confirming must leave it confirmed by that entry, and the same entry again must change
    /// nothing.
    #[error("a confirmation is not kept, or not repeatable")]
    Confirmation,
    /// Another entry, a skip and an adjustment must be refused once it is confirmed.
    #[error("a confirmed occurrence takes a change")]
    ConfirmedChanged,
    /// Voiding its entry must return it to pending, known to have had an entry, and free for a
    /// new one.
    #[error("a voided entry does not return the occurrence to pending")]
    Void,
    /// Voiding an entry that does not confirm it must be refused.
    #[error("an entry that does not confirm the occurrence voids it")]
    StrangerVoid,
    /// Skipping must leave it skipped, refusing a confirmation, an adjustment and another skip.
    #[error("a skip is not kept")]
    Skip,
    /// Undoing a skip must return it to pending, and only a skipped one has a skip to undo.
    #[error("a skip is not undone")]
    Undo,
}

fn confirmations<S: Subject>(subject: &mut S) -> Result<S::Entry, Broken> {
    let fresh = subject.standing();
    let kept = fresh.is_pending() && !fresh.had_entry();
    kept.then_some(()).ok_or(Broken::NotPendingAtFirst)?;
    let kept = subject.adjust().is_ok();
    kept.then_some(()).ok_or(Broken::NotPendingAtFirst)?;
    let entry = subject.entry();
    let first = subject.confirm(entry);
    let again = subject.confirm(entry);
    let kept = subject.standing().confirm(entry).is_ok() && subject.standing().had_entry();
    let kept = first.is_ok() && again.is_ok() && kept;
    kept.then_some(()).ok_or(Broken::Confirmation)?;
    let other = subject.entry();
    let refused = [subject.confirm(other), subject.skip(), subject.adjust()];
    let all = refused
        .iter()
        .all(|found| *found == Err(Refusal::Confirmed));
    all.then_some(()).ok_or(Broken::ConfirmedChanged)?;
    let kept = subject.void(other) == Err(Refusal::NotConfirmed);
    kept.then_some(()).ok_or(Broken::StrangerVoid)?;
    Ok(entry)
}

fn voids<S: Subject>(subject: &mut S, entry: S::Entry) -> Result<(), Broken> {
    let voided = subject.void(entry);
    let after = subject.standing();
    let pending = voided.is_ok() && after.is_pending() && after.had_entry();
    pending.then_some(()).ok_or(Broken::Void)?;
    let kept = subject.void(entry) == Err(Refusal::NotConfirmed);
    kept.then_some(()).ok_or(Broken::StrangerVoid)?;
    let next = subject.entry();
    let kept = subject.confirm(next).is_ok();
    kept.then_some(()).ok_or(Broken::Void)?;
    let kept = subject.void(next).is_ok();
    kept.then_some(()).ok_or(Broken::Void)
}

fn skips<S: Subject>(subject: &mut S) -> Result<(), Broken> {
    let kept = subject.undo_skip() == Err(Refusal::NotSkipped);
    kept.then_some(()).ok_or(Broken::Undo)?;
    let skipped = subject.skip();
    let entry = subject.entry();
    let refused = [subject.confirm(entry), subject.skip(), subject.adjust()];
    let all = refused.iter().all(|found| *found == Err(Refusal::Skipped));
    let kept = skipped.is_ok() && all;
    kept.then_some(()).ok_or(Broken::Skip)?;
    let undone = subject.undo_skip();
    let after = subject.standing();
    let pending = undone.is_ok() && after.is_pending() && after.had_entry();
    pending.then_some(()).ok_or(Broken::Undo)?;
    let kept = subject.adjust().is_ok();
    kept.then_some(()).ok_or(Broken::Undo)
}

/// Checks a new, pending occurrence through a confirmation, a void, a skip and its undo.
///
/// # Errors
///
/// The first rule `subject` breaks.
pub fn check<S: Subject>(subject: &mut S) -> Result<(), Broken> {
    let entry = confirmations(subject)?;
    voids(subject, entry)?;
    skips(subject)
}

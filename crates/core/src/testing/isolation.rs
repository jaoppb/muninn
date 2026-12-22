//! One user cannot read, change or list another's records, and cannot tell them from missing ones.

use std::fmt::Debug;
use std::future::Future;

use crate::event_store::Cause;
use crate::ids::UserId;

/// What a slice answers to its users, for one kind of record.
pub trait Subject: Send + Sync {
    /// What names a record.
    type Key: Copy + PartialEq + Debug + Send + Sync;
    /// What a caller sees: the record, or the refusal.
    type Answer: PartialEq + Debug + Send + Sync;

    /// Makes a record of `owner`.
    fn create(&self, owner: UserId) -> impl Future<Output = Result<Self::Key, Cause>> + Send;

    /// An id that names no record.
    fn missing(&self) -> Self::Key;

    /// What `actor` gets when reading `record`.
    fn read(
        &self,
        actor: UserId,
        record: Self::Key,
    ) -> impl Future<Output = Result<Self::Answer, Cause>> + Send;

    /// What `actor` gets when changing `record`. A change must show in a later read.
    fn change(
        &self,
        actor: UserId,
        record: Self::Key,
    ) -> impl Future<Output = Result<Self::Answer, Cause>> + Send;

    /// The records `actor` is shown.
    fn list(&self, actor: UserId) -> impl Future<Output = Result<Vec<Self::Key>, Cause>> + Send;
}

/// How a slice let one user see another's record.
#[derive(Debug, thiserror::Error)]
pub enum Breach {
    /// The check proves nothing when the owner also gets the missing answer.
    #[error("the owner cannot read their own record")]
    Unreadable,
    /// A change nobody can see cannot show that a stranger made none.
    #[error("the owner's change does not show")]
    Unchanged,
    /// Reading answered differently for another's record and a missing one.
    #[error("another user's record does not read as a missing one")]
    Read,
    /// Changing answered differently for another's record and a missing one.
    #[error("another user's record does not change as a missing one")]
    Change,
    /// The stranger's change took effect.
    #[error("another user changed the record")]
    Changed,
    /// The record is listed to the stranger, or not to its owner.
    #[error("the record is listed to the wrong user")]
    Listed,
    /// The slice itself failed.
    #[error("the slice failed: {0}")]
    Failed(#[from] Cause),
}

/// Two users and a record of the first.
struct Case<K> {
    owner: UserId,
    stranger: UserId,
    record: K,
}

async fn stranger_is_refused<S: Subject>(subject: &S, case: &Case<S::Key>) -> Result<(), Breach> {
    let absent = subject.read(case.stranger, subject.missing()).await?;
    let seen = subject.read(case.stranger, case.record).await?;
    (seen == absent).then_some(()).ok_or(Breach::Read)?;
    let own = subject.read(case.owner, case.record).await?;
    (own != absent).then_some(()).ok_or(Breach::Unreadable)?;
    let absent = subject.change(case.stranger, subject.missing()).await?;
    let seen = subject.change(case.stranger, case.record).await?;
    (seen == absent).then_some(()).ok_or(Breach::Change)?;
    let after = subject.read(case.owner, case.record).await?;
    (after == own).then_some(()).ok_or(Breach::Changed)
}

async fn listed_to_owner_only<S: Subject>(subject: &S, case: &Case<S::Key>) -> Result<(), Breach> {
    let theirs = subject.list(case.stranger).await?;
    let own = subject.list(case.owner).await?;
    let held = !theirs.contains(&case.record) && own.contains(&case.record);
    (held).then_some(()).ok_or(Breach::Listed)
}

async fn owner_can_change<S: Subject>(subject: &S, case: &Case<S::Key>) -> Result<(), Breach> {
    let before = subject.read(case.owner, case.record).await?;
    subject.change(case.owner, case.record).await?;
    let after = subject.read(case.owner, case.record).await?;
    (after != before).then_some(()).ok_or(Breach::Unchanged)
}

/// Runs the whole contract for two different users.
///
/// # Errors
///
/// The first way the slice broke it.
pub async fn check<S: Subject>(subject: &S, owner: UserId, stranger: UserId) -> Result<(), Breach> {
    let record = subject.create(owner).await?;
    let case = Case {
        owner,
        stranger,
        record,
    };
    stranger_is_refused(subject, &case).await?;
    listed_to_owner_only(subject, &case).await?;
    owner_can_change(subject, &case).await
}

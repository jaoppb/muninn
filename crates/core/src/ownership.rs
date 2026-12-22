//! Records belong to one user, and another user's record answers as a missing one (ADR 0006).

use crate::ids::UserId;

/// A record of one user.
pub trait Owned {
    /// Whose it is.
    fn owner(&self) -> UserId;
}

/// The record, if `actor` owns it. Another user's record is `None`, the same as no record.
#[must_use]
pub fn owned_by<T: Owned>(found: Option<T>, actor: UserId) -> Option<T> {
    found.filter(|record| record.owner() == actor)
}

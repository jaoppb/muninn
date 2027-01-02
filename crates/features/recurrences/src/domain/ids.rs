//! The ids of recurrences and of what they refer to.

use muninn_core::ids::UserId;
use muninn_core::typed_id;

typed_id! {
    /// The id of a recurrence.
    RecurrenceId
    /// The id of a bank account.
    AccountId
    /// The id of a credit card.
    CardId
    /// The id of a place money is spent at.
    PlaceId
    /// The id of a source money comes from.
    SourceId
    /// The id of a tag.
    TagId
    /// The id of the entry that confirms an occurrence.
    EntryId
}

/// Which recurrence of which person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecurrenceKey {
    owner: UserId,
    recurrence_id: RecurrenceId,
}

impl RecurrenceKey {
    /// The recurrence `recurrence_id` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, recurrence_id: RecurrenceId) -> Self {
        Self {
            owner,
            recurrence_id,
        }
    }

    /// Whose it is.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// Which one.
    #[must_use]
    pub const fn recurrence_id(&self) -> RecurrenceId {
        self.recurrence_id
    }
}

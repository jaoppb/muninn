//! Which of a person's tags carried interest counts in. It is chosen once and never changes:
//! renaming or archiving the tag keeps it.

use muninn_core::event_store::Aggregate;
use muninn_core::typed_id;

use super::TagId;

typed_id! {
    /// The id of a person's choice, which is the person's own id: there is one.
    InterestId
}

/// The choice as folded from its event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterestChoice {
    tag: TagId,
}

impl InterestChoice {
    /// The chosen tag.
    #[must_use]
    pub const fn tag(self) -> TagId {
        self.tag
    }
}

/// What happens to the choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterestEvent {
    /// Carried interest counts in this tag from now on.
    TagChosen(TagId),
}

/// A history that cannot be folded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InterestError {
    /// A second choice.
    #[error("the interest tag is already chosen")]
    ChosenTwice,
}

impl Aggregate for InterestChoice {
    type Identity = InterestId;
    type Event = InterestEvent;
    type Error = InterestError;

    const STREAM_TYPE: &'static str = "entries.interest";

    fn apply(state: Option<Self>, event: &InterestEvent) -> Result<Self, InterestError> {
        let InterestEvent::TagChosen(tag) = event;
        match state {
            Some(_) => Err(InterestError::ChosenTwice),
            None => Ok(Self { tag: *tag }),
        }
    }
}

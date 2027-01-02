//! The write of one in-memory stream, checked and committed under the store's lock.

use muninn_core::event_store::{Aggregate, AppendError, ExpectedVersion};

use super::store::{Stream, Streams};
use crate::store::events::batch::Target;
use crate::store::events::position_for;

/// A staged write of any aggregate.
pub(super) trait Staged: Send {
    /// The stream written.
    fn target(&self) -> Target;

    /// Refuses a stream that is not the owner's or not where the write expects.
    fn check(&self, streams: &Streams) -> Result<(), AppendError>;

    /// Adds the events to the stream, opening it when it is new.
    fn commit(self: Box<Self>, streams: &mut Streams);
}

/// The events of one write of aggregate `A`.
pub(super) struct Pending<A: Aggregate> {
    target: Target,
    expected: ExpectedVersion,
    events: Vec<A::Event>,
}

impl<A: Aggregate> Pending<A> {
    pub(super) const fn new(
        target: Target,
        expected: ExpectedVersion,
        events: Vec<A::Event>,
    ) -> Self {
        Self {
            target,
            expected,
            events,
        }
    }
}

impl<A: Aggregate> Staged for Pending<A> {
    fn target(&self) -> Target {
        self.target
    }

    fn check(&self, streams: &Streams) -> Result<(), AppendError> {
        position_for(streams.head(self.target)?, self.expected)?;
        let found = streams.owned(self.target);
        let other = found.is_some_and(|stream| stream.events::<A::Event>().is_none());
        let refusal = || AppendError::Storage("the stream holds other events".into());
        (!other).then_some(()).ok_or_else(refusal)
    }

    fn commit(self: Box<Self>, streams: &mut Streams) {
        let fresh = Stream::new(self.target, Box::new(Vec::<A::Event>::new()));
        streams.open(fresh).extend(self.events);
    }
}

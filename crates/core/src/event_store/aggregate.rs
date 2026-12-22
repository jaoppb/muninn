//! What a stream of events folds into.

use std::error::Error;
use std::fmt::{Debug, Display};
use std::hash::Hash;

use crate::Uuid;

/// The typed id of an aggregate, as declared by [`typed_id!`](crate::typed_id).
pub trait AggregateId:
    Copy + Eq + Hash + Debug + Display + From<Uuid> + Into<Uuid> + Send + Sync + 'static
{
}

impl<T> AggregateId for T where
    T: Copy + Eq + Hash + Debug + Display + From<Uuid> + Into<Uuid> + Send + Sync + 'static
{
}

/// State rebuilt by folding the events of one stream.
pub trait Aggregate: Sized + Debug + Send + Sync + 'static {
    /// The id of one aggregate, and of its stream.
    type Identity: AggregateId;
    /// The domain events of the stream.
    type Event: Clone + Debug + Send + Sync + 'static;
    /// Why a history cannot be folded.
    type Error: Error + Send + Sync + 'static;

    /// The stored stream type, `<slice>.<aggregate>` in snake case. It never changes.
    const STREAM_TYPE: &'static str;

    /// The state after `event`. `state` is `None` before the first event.
    ///
    /// # Errors
    ///
    /// [`Aggregate::Error`] when `event` cannot follow `state`.
    fn apply(state: Option<Self>, event: &Self::Event) -> Result<Self, Self::Error>;

    /// Folds a history in order. No events give `None`.
    ///
    /// # Errors
    ///
    /// The first error of [`Aggregate::apply`].
    fn fold<'events>(
        events: impl IntoIterator<Item = &'events Self::Event>,
    ) -> Result<Option<Self>, Self::Error> {
        events
            .into_iter()
            .try_fold(None, |state, event| Self::apply(state, event).map(Some))
    }
}

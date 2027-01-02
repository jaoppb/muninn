//! The event-sourcing contracts, used the way a slice uses them.

use std::future::{self, Future};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use muninn_core::event_store::{
    Aggregate, AppendError, EventStream, LoadError, LoadedStream, NonEmpty, Part, StreamRef,
    StreamVersion, StreamWrite,
};
use muninn_core::ids::{IdGenerator, UserId};
use muninn_core::{Uuid, typed_id};

typed_id! {
    /// The id of a counter.
    CounterId
}

#[derive(Debug, Clone)]
enum CounterEvent {
    Opened,
    Counted,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("a counter is opened exactly once, before it counts")]
struct OutOfOrder;

#[derive(Debug, PartialEq, Eq)]
struct Counter(usize);

impl Aggregate for Counter {
    type Identity = CounterId;
    type Event = CounterEvent;
    type Error = OutOfOrder;

    const STREAM_TYPE: &'static str = "test.counter";

    fn apply(state: Option<Self>, event: &CounterEvent) -> Result<Self, OutOfOrder> {
        match (state, event) {
            (None, CounterEvent::Opened) => Ok(Self(0)),
            (Some(Self(count)), CounterEvent::Counted) => Ok(Self(count.saturating_add(1))),
            _ => Err(OutOfOrder),
        }
    }
}

struct EmptyStore;

impl EventStream<Counter> for EmptyStore {
    fn load(
        &self,
        _stream: StreamRef<Counter>,
    ) -> impl Future<Output = Result<LoadedStream<Counter>, LoadError>> + Send {
        future::ready(Err(LoadError::NotFound))
    }

    fn append(
        &self,
        _stream: StreamRef<Counter>,
        write: StreamWrite<Counter>,
    ) -> impl Future<Output = Result<StreamVersion, AppendError>> + Send {
        let appended = write.events().iter().count();
        future::ready(
            u64::try_from(appended.saturating_sub(1))
                .ok()
                .and_then(|more| StreamVersion::FIRST.advanced_by(more))
                .ok_or(AppendError::NotFound),
        )
    }

    fn stage(
        &self,
        _stream: StreamRef<Counter>,
        write: StreamWrite<Counter>,
    ) -> Result<Part, AppendError> {
        Ok(Part::new(write.into_events()))
    }
}

struct FixedIds;

impl IdGenerator for FixedIds {
    fn next_uuid(&self) -> Uuid {
        Uuid::from_u128(7)
    }
}

#[test]
fn a_history_folds_in_order() {
    let history = [CounterEvent::Opened, CounterEvent::Counted];
    assert_eq!(Counter::fold(&history), Ok(Some(Counter(1))));
    assert_eq!(Counter::fold(&[]), Ok(None));
}

#[test]
fn an_impossible_history_is_an_error() {
    assert_eq!(Counter::fold(&[CounterEvent::Counted]), Err(OutOfOrder));
}

#[test]
fn the_port_is_usable_without_an_async_runtime() {
    let owner: UserId = FixedIds.generate();
    let stream = StreamRef::<Counter>::new(owner, FixedIds.generate());
    let load = pin!(EmptyStore.load(stream));
    let polled = load.poll(&mut Context::from_waker(Waker::noop()));
    assert!(matches!(polled, Poll::Ready(Err(LoadError::NotFound))));
}

#[test]
fn typed_ids_print_as_their_uuid() {
    let counter = CounterId::from(Uuid::from_u128(7));
    assert_eq!(counter.to_string(), "00000000-0000-0000-0000-000000000007");
    assert_eq!(Uuid::from(counter), Uuid::from_u128(7));
}

#[test]
fn a_non_empty_list_keeps_its_order() {
    let mut events = NonEmpty::new(1);
    events.extend([2, 3]);
    assert_eq!(events.into_iter().collect::<Vec<_>>(), [1, 2, 3]);
}

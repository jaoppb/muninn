//! Stream and event types are stored in the clear forever, so their shape is checked at append.

use super::support::{Counter, CounterEvent, CounterId, Never, Outcome, Scratch, run, user};
use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate, AppendError, Cause, EventContext, EventStream, ExpectedVersion, NonEmpty, StreamRef,
    StreamWrite,
};
use muninn_core::ids::IdGenerator as _;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::Store;
use muninn_shared::store::events::{
    EncodedEvent, EventCodec, MemoryEventStream, NameError, RecordedEvent,
};

/// A codec that names its events `name`.
#[derive(Debug)]
struct Named(&'static str);

impl EventCodec<CounterEvent> for Named {
    fn encode(&self, _event: &CounterEvent) -> Result<EncodedEvent, Cause> {
        Ok(EncodedEvent::new(self.0, 1, b"1".to_vec()))
    }

    fn decode(&self, _record: RecordedEvent<'_>) -> Result<CounterEvent, Cause> {
        Ok(CounterEvent::Opened)
    }
}

/// An aggregate whose stream type is not `<slice>.<aggregate>`.
macro_rules! misnamed {
    ($name:ident, $stream_type:literal) => {
        #[derive(Debug)]
        struct $name;

        impl Aggregate for $name {
            type Identity = CounterId;
            type Event = CounterEvent;
            type Error = Never;

            const STREAM_TYPE: &'static str = $stream_type;

            fn apply(_state: Option<Self>, _event: &CounterEvent) -> Result<Self, Never> {
                Ok(Self)
            }
        }
    };
}

misnamed!(NoSlice, "counter");
misnamed!(Capitalised, "test.Counter");
misnamed!(Spaced, "test.my counter");

/// The name error behind a refused append to a new stream.
fn refusal<A>(adapter: &impl EventStream<A>) -> Outcome<NameError>
where
    A: Aggregate<Identity = CounterId, Event = CounterEvent>,
{
    let stream = StreamRef::<A>::new(user(), UuidV7Ids.generate());
    let correlation = UuidV7Ids.generate();
    let occurred = Instant::from_unix_millis(5);
    let context = EventContext::new(stream.owner(), occurred, correlation);
    let events = NonEmpty::new(CounterEvent::Opened);
    let write = StreamWrite::new(ExpectedVersion::NoStream, events, context);
    let refused = run(adapter.append(stream, write))?;
    let Err(AppendError::Storage(cause)) = refused else {
        return Err(format!("not refused: {refused:?}").into());
    };
    let named = cause.downcast::<NameError>();
    Ok(*named.map_err(|other| other.to_string())?)
}

/// Both adapters refuse the stream type of `A`.
fn both_refuse<A>(scratch: &Scratch, stream_type: &'static str)
where
    A: Aggregate<Identity = CounterId, Event = CounterEvent>,
{
    let expected = NameError::StreamType(stream_type);
    let memory = MemoryEventStream::<A>::default();
    assert_eq!(refusal(&memory).unwrap(), expected);
    let store = scratch.store().unwrap();
    let sqlite = store.events::<A, _>(Named("test.Opened"));
    assert_eq!(refusal(&sqlite).unwrap(), expected);
    assert_eq!(stored(scratch).unwrap(), 0);
}

fn stored(scratch: &Scratch) -> Outcome<i64> {
    let count = "SELECT COUNT(*) FROM events";
    Ok(scratch.raw()?.query_row(count, [], |row| row.get(0))?)
}

#[test]
fn a_stream_type_of_another_shape_is_refused_by_both_adapters() {
    let scratch = Scratch::new().unwrap();
    both_refuse::<NoSlice>(&scratch, "counter");
    both_refuse::<Capitalised>(&scratch, "test.Counter");
    both_refuse::<Spaced>(&scratch, "test.my counter");
}

#[test]
fn an_event_type_of_another_shape_is_refused_and_nothing_is_written() {
    let scratch = Scratch::new().unwrap();
    let store: Store = scratch.store().unwrap();
    for name in [
        "Opened",
        "test.opened",
        "other.Opened",
        "testOpened",
        "test.Opened now",
    ] {
        let adapter = store.events::<Counter, _>(Named(name));
        assert_eq!(refusal(&adapter).unwrap(), NameError::EventType(name));
    }
    assert_eq!(stored(&scratch).unwrap(), 0);
}

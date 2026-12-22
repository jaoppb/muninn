//! A scratch directory, a small aggregate with its codec, and a runtime, for the store tests.

use std::error::Error;
use std::fs::{DirBuilder, Permissions};
use std::future::Future;
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate, AppendError, Cause, EventContext, EventStream, ExpectedVersion, NonEmpty, StreamRef,
    StreamVersion, StreamWrite,
};
use muninn_core::ids::{CorrelationId, IdGenerator as _, UserId};
use muninn_core::typed_id;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent, SqliteEventStream};
use muninn_shared::store::{OpenError, Opened, Sources, Store, StoreSettings};

pub(super) type Outcome<T> = Result<T, Box<dyn Error>>;

/// `#[tokio::test]` expands to lint exceptions the workspace forbids.
pub(super) fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

typed_id! {
    /// The id of a counter.
    CounterId
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CounterEvent {
    Opened,
    Counted,
}

#[derive(Debug, thiserror::Error)]
#[error("never fails")]
pub(super) struct Never;

#[derive(Debug)]
pub(super) struct Counter;

impl Aggregate for Counter {
    type Identity = CounterId;
    type Event = CounterEvent;
    type Error = Never;

    const STREAM_TYPE: &'static str = "test.counter";

    fn apply(_state: Option<Self>, _event: &CounterEvent) -> Result<Self, Never> {
        Ok(Self)
    }
}

/// Events are stored as the JSON string of their name.
#[derive(Debug, Clone, Copy)]
pub(super) struct CounterCodec;

impl EventCodec<CounterEvent> for CounterCodec {
    fn encode(&self, event: &CounterEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, name) = match event {
            CounterEvent::Opened => ("test.Opened", "opened"),
            CounterEvent::Counted => ("test.Counted", "counted"),
        };
        Ok(EncodedEvent::new(event_type, 1, serde_json::to_vec(name)?))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<CounterEvent, Cause> {
        match (record.event_type(), record.schema_version()) {
            ("test.Opened", 1) => Ok(CounterEvent::Opened),
            ("test.Counted", 1) => Ok(CounterEvent::Counted),
            _ => Err("unknown event".into()),
        }
    }
}

pub(super) type Counters = SqliteEventStream<Counter, CounterCodec>;

/// A scratch directory: the database goes in `data/`, the key in `secret/`.
#[derive(Debug, Clone)]
pub(super) struct Scratch(PathBuf);

impl Scratch {
    pub(super) fn new() -> Outcome<Self> {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
        DirBuilder::new().mode(0o700).create(&root)?;
        DirBuilder::new().mode(0o700).create(root.join("secret"))?;
        Ok(Self(root))
    }

    pub(super) fn path(&self, relative: &str) -> PathBuf {
        self.0.join(relative)
    }

    pub(super) fn database(&self) -> PathBuf {
        self.path("data/muninn.db")
    }

    pub(super) fn key(&self) -> PathBuf {
        self.path("secret/master.key")
    }

    pub(super) fn write_key(&self, bytes: &[u8]) -> Outcome<()> {
        run(tokio::fs::write(self.key(), bytes))??;
        std::fs::set_permissions(self.key(), Permissions::from_mode(0o600))?;
        Ok(())
    }

    pub(super) fn open(&self) -> Outcome<Result<Opened, OpenError>> {
        let settings = StoreSettings::new(self.database(), self.key());
        run(Store::open(settings, Sources::default()))
    }

    pub(super) fn store(&self) -> Outcome<Store> {
        Ok(self.open()??.store().clone())
    }

    /// A second connection, as someone with the file would have.
    pub(super) fn raw(&self) -> Outcome<rusqlite::Connection> {
        Ok(rusqlite::Connection::open(self.database())?)
    }
}

pub(super) fn counters(store: &Store) -> Counters {
    store.events(CounterCodec)
}

pub(super) fn user() -> UserId {
    UuidV7Ids.generate()
}

pub(super) fn stream(owner: UserId) -> StreamRef<Counter> {
    StreamRef::new(owner, UuidV7Ids.generate())
}

pub(super) fn write(
    stream: StreamRef<Counter>,
    expected: ExpectedVersion,
    events: &[CounterEvent],
) -> Outcome<StreamWrite<Counter>> {
    let (first, rest) = events.split_first().ok_or("no events")?;
    let mut list = NonEmpty::new(first.clone());
    list.extend(rest.iter().cloned());
    let correlation: CorrelationId = UuidV7Ids.generate();
    let context = EventContext::new(stream.owner(), Instant::from_unix_millis(5), correlation);
    Ok(StreamWrite::new(expected, list, context))
}

/// A stream and where an append expects it to be.
#[derive(Debug, Clone, Copy)]
pub(super) struct Target {
    stream: StreamRef<Counter>,
    expected: ExpectedVersion,
}

pub(super) fn expecting(stream: StreamRef<Counter>, expected: ExpectedVersion) -> Target {
    Target { stream, expected }
}

/// Appends `events` where `target` says.
pub(super) fn append(
    adapter: &impl EventStream<Counter>,
    target: Target,
    events: &[CounterEvent],
) -> Outcome<Result<StreamVersion, AppendError>> {
    let write = write(target.stream, target.expected, events)?;
    run(adapter.append(target.stream, write))
}

pub(super) fn version(position: u64) -> Outcome<StreamVersion> {
    Ok(StreamVersion::new(position.try_into()?))
}

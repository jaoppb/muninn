//! The SQLite adapter of the store port, generic over a slice's codec.

use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use muninn_core::Uuid;
use muninn_core::event_store::{
    Aggregate, AppendError, Cause, EventStream, LoadError, LoadedStream, Part, StreamRef,
    StreamVersion, StreamWrite,
};

use super::append::{Also, Work, append};
use super::batch::{Batch, Target};
use super::codec::{EncodedEvent, EventCodec, RecordedEvent};
use super::load::{Record, load};
use super::names::{check_event_type, slice_of};
use super::non_empty;
use crate::store::Store;
use rusqlite::Transaction;

/// The streams of one aggregate in the database. Payloads are encrypted with the owner's key.
pub struct SqliteEventStream<A, C> {
    store: Store,
    codec: Arc<C>,
    aggregate: PhantomData<fn() -> A>,
}

impl<A, C> Clone for SqliteEventStream<A, C> {
    fn clone(&self) -> Self {
        Self {
            store: self.store.clone(),
            codec: Arc::clone(&self.codec),
            aggregate: PhantomData,
        }
    }
}

impl<A, C> fmt::Debug for SqliteEventStream<A, C> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SqliteEventStream")
            .finish_non_exhaustive()
    }
}

impl<A: Aggregate, C: EventCodec<A::Event>> SqliteEventStream<A, C> {
    pub(crate) fn new(store: Store, codec: C) -> Self {
        Self {
            store,
            codec: Arc::new(codec),
            aggregate: PhantomData,
        }
    }

    fn target(stream: StreamRef<A>) -> Target {
        let stream_id: Uuid = stream.aggregate_id().into();
        Target::new(A::STREAM_TYPE, stream_id, stream.owner())
    }

    fn batch(&self, stream: StreamRef<A>, write: &StreamWrite<A>) -> Result<Batch, Cause> {
        let slice = slice_of(A::STREAM_TYPE)?;
        let events = write.events().iter();
        let events = events.map(|event| self.encoded(event, slice));
        let events = events.collect::<Result<_, _>>()?;
        Ok(Batch::new(Self::target(stream), write, events))
    }

    fn encoded(&self, event: &A::Event, slice: &str) -> Result<EncodedEvent, Cause> {
        let encoded = self.codec.encode(event)?;
        check_event_type(encoded.event_type(), slice)?;
        Ok(encoded)
    }

    fn decoded(&self, record: &Record) -> Result<A::Event, LoadError> {
        let recorded = RecordedEvent::new(
            record.kind().event_type(),
            record.kind().schema_version(),
            record.json(),
        );
        let decoded = self.codec.decode(recorded);
        decoded.map_err(LoadError::Undecodable)
    }
}

/// A write and what commits with it, for the ordinary tables that must change with the events.
pub struct Accompanied<A: Aggregate> {
    write: StreamWrite<A>,
    also: Also,
}

impl<A: Aggregate> fmt::Debug for Accompanied<A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Accompanied")
            .finish_non_exhaustive()
    }
}

impl<A: Aggregate> Accompanied<A> {
    /// `write`, and `also` run in its transaction. `also` failing rolls the append back.
    pub fn new(
        write: StreamWrite<A>,
        also: impl FnOnce(&Transaction<'_>) -> Result<(), Cause> + Send + 'static,
    ) -> Self {
        Self {
            write,
            also: Box::new(also),
        }
    }
}

impl<A: Aggregate, C: EventCodec<A::Event>> SqliteEventStream<A, C> {
    /// Appends like [`EventStream::append`], in one transaction with the accompanying write.
    ///
    /// # Errors
    ///
    /// As [`EventStream::append`]; the accompanying write failing is [`AppendError::Storage`].
    pub async fn append_with(
        &self,
        stream: StreamRef<A>,
        accompanied: Accompanied<A>,
    ) -> Result<StreamVersion, AppendError> {
        let Accompanied { write, also } = accompanied;
        let batch = self.batch(stream, &write).map_err(AppendError::Storage)?;
        let work = Work::new(batch, also);
        let store = self.store.clone();
        self.store
            .database()
            .call(move |connection| append(connection, &store, work))
            .await
            .map_err(|error| AppendError::Storage(error.into()))?
    }
}

impl<A: Aggregate, C: EventCodec<A::Event>> EventStream<A> for SqliteEventStream<A, C> {
    async fn load(&self, stream: StreamRef<A>) -> Result<LoadedStream<A>, LoadError> {
        let target = Self::target(stream);
        let master = self.store.master().clone();
        let loaded = self
            .store
            .database()
            .call(move |connection| load(connection, &master, target))
            .await
            .map_err(|error| LoadError::Storage(error.into()))??;
        let events = loaded.records().iter().map(|record| self.decoded(record));
        let events = non_empty(events.collect::<Result<Vec<_>, _>>()?);
        let events = events.ok_or(LoadError::NotFound)?;
        Ok(LoadedStream::new(events, loaded.version()))
    }

    async fn append(
        &self,
        stream: StreamRef<A>,
        write: StreamWrite<A>,
    ) -> Result<StreamVersion, AppendError> {
        self.append_with(stream, Accompanied::new(write, |_| Ok(())))
            .await
    }

    fn stage(&self, stream: StreamRef<A>, write: StreamWrite<A>) -> Result<Part, AppendError> {
        let batch = self.batch(stream, &write).map_err(AppendError::Storage)?;
        Ok(Part::new(Work::new(batch, Box::new(|_| Ok(())))))
    }
}

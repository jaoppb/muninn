//! [`Ledgers`] over the event stream, and [`AccountPayments`] over the read model.

use muninn_core::event_store::{
    AppendError, AtomicAppend as _, AtomicError, AtomicWrite, EventStream as _, ExpectedVersion,
    Guard, LoadError, NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::money::Money;

use super::{LedgerCodec, SqliteCards, payments, port_error};
use crate::application::{
    AccountPayments, LedgerChange, LedgerStream, Ledgers, PaidQuery, PortError, WriteError,
};
use crate::domain::{CardKey, Ledger};

fn refused(expected: ExpectedVersion, error: AppendError) -> WriteError {
    use AppendError::{NotFound, VersionConflict};
    match error {
        VersionConflict { .. } => WriteError::Stale,
        NotFound if expected == ExpectedVersion::NoStream => WriteError::Stale,
        other => port_error(other).into(),
    }
}

impl Ledgers for SqliteCards {
    async fn ledger(&self, key: CardKey) -> Result<LedgerStream, PortError> {
        let stream = StreamRef::new(key.owner(), key.card_id());
        let ledgers = self.store().events::<Ledger, _>(LedgerCodec);
        let loaded = match ledgers.load(stream).await {
            Err(LoadError::NotFound) => return Ok(LedgerStream::default()),
            other => other.map_err(port_error)?,
        };
        let version = loaded.version();
        let ledger = loaded.into_events().into_iter();
        let mut ledger = ledger.into_iter();
        let ledger = ledger.try_fold(Ledger::default(), |ledger, event| ledger.after(&event));
        let ledger = ledger.map_err(|error| PortError::Failed(error.into()))?;
        Ok(LedgerStream::new(ledger, Some(version)))
    }

    async fn record(&self, change: LedgerChange, relied: Option<Guard>) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(*change.event());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.card_id());
        let ledgers = self.store().events::<Ledger, _>(LedgerCodec);
        let staged = ledgers.stage(stream, write);
        let staged = staged.map_err(|error| refused(change.expected(), error))?;
        let appended = self
            .store()
            .append(AtomicWrite::new(staged).guarded(relied));
        appended.await.map(drop).map_err(|error| match error {
            AtomicError::Part { error, .. } => refused(change.expected(), error),
            AtomicError::Guard { .. } => WriteError::Moved,
            AtomicError::Storage(cause) => port_error(cause).into(),
        })
    }
}

impl AccountPayments for SqliteCards {
    async fn paid_from(&self, query: PaidQuery) -> Result<Money, PortError> {
        let summed = self
            .store()
            .call(move |connection| payments::paid_from(connection, query));
        let minor_units = summed.await.map_err(port_error)?;
        Ok(Money::new(minor_units, query.currency()))
    }
}

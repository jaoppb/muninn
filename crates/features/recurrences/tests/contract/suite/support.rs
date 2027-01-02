//! Both repositories and the use cases over them, with other slices faked.

use std::error::Error;
use std::future::{Future, ready};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::event_store::StreamVersion;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_recurrences::adapters::memory::InMemoryRecurrences;
use muninn_recurrences::adapters::sqlite::{MIGRATIONS, RecurrencesReadModel, SqliteRecurrences};
use muninn_recurrences::application::{
    Availability, Catalog, OccurrenceChange, OccurrenceView, Outside, PortError, RecurrenceBook,
    RecurrenceBookPorts, RecurrenceChange, RecurrenceRefusal, RecurrenceRequest, RecurrenceView,
    Recurrences, Standing, Today, WriteError,
};
use muninn_recurrences::domain::{
    Amount, DayOfMonth, Declaration, EntryId, FallsOn, Interval, Limit, Method, Payment, Plan,
    RecurrenceError, RecurrenceKey, Reference, Rule, Spending, Terms,
};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::ReadModels;
use muninn_shared::store::{Sources, Store, StoreSettings};

use super::entries::{Appender, Ledger};

pub(super) type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// The records of other slices: every reference is active unless said otherwise.
#[derive(Debug, Clone, Default)]
pub(super) struct Records(Arc<Mutex<Vec<Said>>>);

#[derive(Debug, Clone, Copy)]
struct Said {
    about: Reference,
    standing: Option<Standing>,
}

impl Records {
    pub(super) fn set(&self, reference: Reference, standing: Option<Standing>) {
        let said = Said {
            about: reference,
            standing,
        };
        self.0.lock().unwrap().push(said);
    }
}

impl Catalog for Records {
    fn standing(
        &self,
        _owner: UserId,
        reference: Reference,
    ) -> impl Future<Output = Result<Option<Standing>, PortError>> + Send {
        let active = Some(Standing::new(Availability::Active));
        let said = self.0.lock().unwrap();
        let found = said.iter().rev().find(|each| each.about == reference);
        let standing = found.map_or(active, |each| each.standing);
        drop(said);
        ready(Ok(standing))
    }
}

/// A person's day, set by hand.
#[derive(Debug, Clone)]
pub(super) struct Day(Arc<Mutex<CalendarDate>>);

impl Today for Day {
    fn today(
        &self,
        _owner: UserId,
    ) -> impl Future<Output = Result<CalendarDate, PortError>> + Send {
        ready(Ok(*self.0.lock().unwrap()))
    }
}

pub(super) struct Ports<R>(std::marker::PhantomData<R>);

impl<R: Recurrences + 'static> RecurrenceBookPorts for Ports<R> {
    type Store = R;
    type Catalog = Records;
    type Today = Day;
    type Entries = Ledger;
}

/// The use cases and what stands in for the rest of the app.
pub(super) struct World<R: Recurrences + 'static> {
    pub(super) book: RecurrenceBook<Ports<R>>,
    pub(super) records: Records,
    pub(super) entries: Ledger,
    day: Day,
}

impl<R: Recurrences + 'static> World<R> {
    fn new(store: R, appender: Appender) -> Self {
        let records = Records::default();
        let day = Day(Arc::new(Mutex::new(date("2027-01-02"))));
        let clock = ManualClock::new(Instant::from_unix_millis(0));
        let entries = Ledger::over(appender);
        let outside = Outside::new(records.clone(), day.clone(), entries.clone());
        let book = RecurrenceBook::new(store, outside, Arc::new(clock));
        Self {
            book,
            records,
            entries,
            day,
        }
    }

    pub(super) fn today_is(&self, text: &str) {
        *self.day.0.lock().unwrap() = date(text);
    }

    pub(super) async fn declare(&self, owner: UserId) -> Outcome<RecurrenceView> {
        let asked = request(key(owner));
        Ok(self.book.declare(asked, declaration(terms())).await?)
    }
}

pub(super) fn date(text: &str) -> CalendarDate {
    text.parse().unwrap()
}

pub(super) fn user() -> UserId {
    UuidV7Ids.generate()
}

pub(super) fn key(owner: UserId) -> RecurrenceKey {
    RecurrenceKey::new(owner, UuidV7Ids.generate())
}

pub(super) fn request(key: RecurrenceKey) -> RecurrenceRequest {
    RecurrenceRequest::new(key, UuidV7Ids.generate())
}

pub(super) fn change(view: &RecurrenceView) -> RecurrenceChange {
    seen(view.profile().key(), view.profile().version())
}

pub(super) fn seen(key: RecurrenceKey, version: StreamVersion) -> RecurrenceChange {
    RecurrenceChange::new(request(key), version)
}

/// A change of the occurrence of `period`, by who saw the recurrence as `view` has it.
pub(super) fn first_seen(view: &RecurrenceView, period: &str) -> OccurrenceChange {
    OccurrenceChange::new(change(view), period.parse().unwrap())
}

/// A change of the occurrence of `view`, by who saw it as it is there.
pub(super) fn seeing(view: &OccurrenceView) -> OccurrenceChange {
    let place = view.place();
    OccurrenceChange::new(seen(place.key(), place.version()), view.kept().period())
}

pub(super) fn entry() -> EntryId {
    UuidV7Ids.generate()
}

/// Whether the rules of recurrences refused with `expected`.
pub(super) fn refused_as<T>(
    result: &Result<T, RecurrenceRefusal>,
    expected: RecurrenceError,
) -> bool {
    matches!(result, Err(RecurrenceRefusal::State(found)) if *found == expected)
}

/// Whether the change was refused for having seen an older version.
pub(super) const fn stale<T>(result: &Result<T, RecurrenceRefusal>) -> bool {
    matches!(result, Err(RecurrenceRefusal::Write(WriteError::Stale)))
}

pub(super) fn terms() -> Terms {
    let payment = Payment::Spent {
        place: UuidV7Ids.generate(),
        spending: Spending::Account {
            account: UuidV7Ids.generate(),
            method: Method::Pix,
        },
    };
    Terms::new(value(Currency::BRL), payment)
}

pub(super) fn value(currency: Currency) -> Amount {
    Amount::new(Money::new(5000, currency)).unwrap()
}

/// The 10th of every month.
pub(super) fn plan(terms: Terms) -> Plan {
    let falls_on = FallsOn::Day(DayOfMonth::new(10).unwrap());
    let rule = Rule::new(Interval::new(1).unwrap(), falls_on);
    Plan::new(rule, terms, Limit::Never)
}

pub(super) fn declaration(terms: Terms) -> Declaration {
    Declaration::new(plan(terms), date("2027-01-02"))
}

pub(super) fn run<T>(future: impl Future<Output = Outcome<T>>) -> Outcome<T> {
    tokio::runtime::Runtime::new()?.block_on(future)
}

pub(super) fn memory() -> World<InMemoryRecurrences> {
    let store = InMemoryRecurrences::default();
    let appender = Appender::Memory(store.store().clone());
    World::new(store, appender)
}

pub(super) fn sqlite() -> Outcome<World<SqliteRecurrences>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
    let store = tokio::runtime::Runtime::new()?.block_on(opened(root))?;
    let appender = Appender::Sqlite(store.clone());
    Ok(World::new(SqliteRecurrences::new(store), appender))
}

async fn opened(root: PathBuf) -> Outcome<Store> {
    tokio::fs::create_dir_all(&root).await?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(ReadModels::default().with(RecurrencesReadModel)?);
    let store = Store::open(settings, Sources::default())
        .await?
        .store()
        .clone();
    store.behind_read_models().await?;
    Ok(store)
}

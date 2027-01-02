//! Both repositories and the use cases over them, on a clock set by hand.

use std::error::Error;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use muninn_core::calendar::{Instant, TimeZone};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_preferences::adapters::memory::InMemoryPreferences;
use muninn_preferences::adapters::sqlite::{
    DisplayReadModel, MIGRATIONS, PreferencesReadModel, SqlitePreferences,
};
use muninn_preferences::application::{Choosing, Picking, PreferenceBook, Preferences};
use muninn_preferences::domain::{Display, DisplayEvent, ZoneSettings};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::ReadModels;
use muninn_shared::store::{Sources, Store, StoreSettings};

pub(super) type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// The use cases and the hand that moves their clock.
pub(super) struct World<R> {
    pub(super) book: PreferenceBook<R>,
    pub(super) clock: ManualClock,
}

impl<R: Preferences> World<R> {
    fn new(preferences: R) -> Self {
        let clock = ManualClock::new(Instant::from_unix_millis(0));
        let book = PreferenceBook::new(preferences, Arc::new(clock.clone()));
        Self { book, clock }
    }

    pub(super) fn set(&self, moment: &str) -> Outcome<()> {
        let stamp: jiff::Timestamp = moment.parse()?;
        self.clock
            .set(Instant::from_unix_millis(stamp.as_millisecond()));
        Ok(())
    }

    /// Chooses `zone`, or the default for `None`, from the version there is now.
    pub(super) async fn choose(&self, actor: UserId, zone: Option<&str>) -> Outcome<ZoneSettings> {
        let seen = self.book.settings(actor).await?.choice().version();
        let zone = zone.map(str::parse::<TimeZone>).transpose()?;
        Ok(self
            .book
            .choose(asking(actor, zone).having_seen(seen))
            .await?)
    }

    async fn day_at(&self, actor: UserId, moment: &str) -> Outcome<String> {
        self.set(moment)?;
        Ok(self.book.today(actor).await?.to_string())
    }

    pub(super) async fn serve(&self, zone: &str) -> Outcome<()> {
        Ok(self.book.record_default(zone.parse()?).await?)
    }
}

/// The day it is for `actor` at each of `moments`.
pub(super) async fn days<R: Preferences, const N: usize>(
    world: &World<R>,
    actor: UserId,
    moments: [&str; N],
) -> Outcome<Vec<String>> {
    let mut days = Vec::new();
    for moment in moments {
        days.push(world.day_at(actor, moment).await?);
    }
    Ok(days)
}

/// Makes the choice of `event` from the version there is now.
pub(super) async fn pick<R: Preferences>(
    world: &World<R>,
    actor: UserId,
    event: DisplayEvent,
) -> Outcome<Display> {
    let seen = world.book.display(actor).await?.version_of(event);
    let asked = picking(actor, event).having_seen(seen);
    Ok(world.book.pick(asked).await?)
}

pub(super) fn picking(actor: UserId, event: DisplayEvent) -> Picking {
    Picking::new(actor, UuidV7Ids.generate(), event)
}

pub(super) fn asking(actor: UserId, zone: Option<TimeZone>) -> Choosing {
    Choosing::new(actor, UuidV7Ids.generate(), zone)
}

pub(super) fn user() -> UserId {
    UuidV7Ids.generate()
}

pub(super) fn run<T>(future: impl Future<Output = Outcome<T>>) -> Outcome<T> {
    tokio::runtime::Runtime::new()?.block_on(future)
}

pub(super) fn memory() -> World<InMemoryPreferences> {
    World::new(InMemoryPreferences::default())
}

pub(super) fn sqlite() -> Outcome<World<SqlitePreferences>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
    let store = tokio::runtime::Runtime::new()?.block_on(opened(root))?;
    Ok(World::new(SqlitePreferences::new(store)))
}

async fn opened(root: PathBuf) -> Outcome<Store> {
    tokio::fs::create_dir_all(&root).await?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(
            ReadModels::default()
                .with(PreferencesReadModel)?
                .with(DisplayReadModel)?,
        );
    let store = Store::open(settings, Sources::default())
        .await?
        .store()
        .clone();
    store.behind_read_models().await?;
    Ok(store)
}

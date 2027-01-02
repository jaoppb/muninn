//! A person's today, which `preferences` answers, as the other slices ask for it.

use std::sync::Arc;

use muninn_cards::application::{PortError as CardsPortError, Today as CardsToday};
use muninn_core::calendar::{CalendarDate, Clock};
use muninn_core::ids::UserId;
use muninn_entries::application::{PortError as EntriesPortError, Today as EntriesToday};
use muninn_preferences::adapters::http::PreferenceService;
use muninn_preferences::adapters::sqlite::SqlitePreferences;
use muninn_preferences::application::{PortError, PreferenceBook};
use muninn_recurrences::application::{
    PortError as RecurrencesPortError, Today as RecurrencesToday,
};
use muninn_reports::application::{PortError as ReportsPortError, Today as ReportsToday};
use muninn_shared::store::Store;

/// The day it is for each person, by the zone they keep in `preferences`.
#[derive(Debug, Clone)]
pub struct PersonDays(Arc<PreferenceService>);

impl PersonDays {
    /// The days of the people whose zones `preferences` keeps.
    #[must_use]
    pub const fn new(preferences: Arc<PreferenceService>) -> Self {
        Self(preferences)
    }
}

impl CardsToday for PersonDays {
    async fn today(&self, owner: UserId) -> Result<CalendarDate, CardsPortError> {
        self.0.today(owner).await.map_err(cards_error)
    }
}

impl EntriesToday for PersonDays {
    async fn today(&self, owner: UserId) -> Result<CalendarDate, EntriesPortError> {
        self.0.today(owner).await.map_err(entries_error)
    }
}

impl ReportsToday for PersonDays {
    async fn today(&self, owner: UserId) -> Result<CalendarDate, ReportsPortError> {
        self.0.today(owner).await.map_err(reports_error)
    }
}

impl RecurrencesToday for PersonDays {
    async fn today(&self, owner: UserId) -> Result<CalendarDate, RecurrencesPortError> {
        self.0.today(owner).await.map_err(recurrences_error)
    }
}

fn cards_error(error: PortError) -> CardsPortError {
    match error {
        PortError::Busy(cause) => CardsPortError::Busy(cause),
        PortError::Failed(cause) => CardsPortError::Failed(cause),
    }
}

fn entries_error(error: PortError) -> EntriesPortError {
    match error {
        PortError::Busy(cause) => EntriesPortError::Busy(cause),
        PortError::Failed(cause) => EntriesPortError::Failed(cause),
    }
}

fn reports_error(error: PortError) -> ReportsPortError {
    match error {
        PortError::Busy(cause) => ReportsPortError::Busy(cause),
        PortError::Failed(cause) => ReportsPortError::Failed(cause),
    }
}

fn recurrences_error(error: PortError) -> RecurrencesPortError {
    match error {
        PortError::Busy(cause) => RecurrencesPortError::Busy(cause),
        PortError::Failed(cause) => RecurrencesPortError::Failed(cause),
    }
}

/// The instants of the server's clock, and the day each person is at.
#[derive(Clone)]
pub struct Calendar {
    clock: Arc<dyn Clock>,
    days: PersonDays,
}

impl std::fmt::Debug for Calendar {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Calendar").finish_non_exhaustive()
    }
}

impl Calendar {
    /// Over the preferences in `store`, reading the time from `clock`.
    #[must_use]
    pub fn new(store: &Store, clock: Arc<dyn Clock>) -> Self {
        let preferences = SqlitePreferences::new(store.clone());
        let book = PreferenceBook::new(preferences, Arc::clone(&clock));
        Self {
            clock,
            days: PersonDays::new(Arc::new(book)),
        }
    }

    pub(crate) fn clock(&self) -> Arc<dyn Clock> {
        Arc::clone(&self.clock)
    }

    pub(crate) fn days(&self) -> PersonDays {
        self.days.clone()
    }

    pub(crate) fn preferences(&self) -> Arc<PreferenceService> {
        Arc::clone(&self.days.0)
    }
}

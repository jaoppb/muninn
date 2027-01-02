//! The port in memory, for tests.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::event_store::{ExpectedVersion, StreamVersion};
use muninn_core::ids::UserId;

use crate::application::{ChoiceWrite, DisplayWrite, PortError, Preferences, WriteError};
use crate::domain::{Choice, ChoiceChange, DefaultChange, Display};

#[derive(Debug, Default)]
struct State {
    choices: HashMap<UserId, Vec<ChoiceChange>>,
    displays: HashMap<UserId, Display>,
    defaults: Vec<DefaultChange>,
}

/// Preferences that live as long as the value and its clones.
#[derive(Debug, Clone, Default)]
pub struct InMemoryPreferences(Arc<Mutex<State>>);

impl InMemoryPreferences {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The number of the change that follows `seen`.
fn after(seen: Option<StreamVersion>) -> u64 {
    let number = seen.map(|seen| seen.get().get());
    number.map_or(1, |number| number.saturating_add(1))
}

/// The version after `count` events, `None` for none.
fn version(count: impl TryInto<u64>) -> Option<StreamVersion> {
    let number: u64 = count.try_into().ok()?;
    number.try_into().ok().map(StreamVersion::new)
}

impl InMemoryPreferences {
    fn current(&self, owner: UserId) -> Choice {
        let made = self.state().choices.get(&owner).cloned();
        let made = made.unwrap_or_default();
        let zone = made.last().and_then(|change| change.zone().cloned());
        let found = version(made.len()).map(|version| Choice::new(zone, version));
        found.unwrap_or_default()
    }

    fn append(&self, change: &ChoiceWrite) -> Result<(), WriteError> {
        let mut state = self.state();
        let made = state.choices.entry(change.owner()).or_default();
        let expected = match change.expected() {
            ExpectedVersion::NoStream => None,
            ExpectedVersion::Exact(version) => Some(version),
        };
        let unchanged = (version(made.len()) == expected).then_some(());
        unchanged.ok_or(WriteError::Stale)?;
        let moment = change.context().occurred_at();
        made.push(ChoiceChange::new(moment, change.event().zone().cloned()));
        drop(state);
        Ok(())
    }
}

impl InMemoryPreferences {
    fn shown(&self, owner: UserId) -> Display {
        let found = self.state().displays.get(&owner).copied();
        found.unwrap_or_default()
    }

    fn apply(&self, change: DisplayWrite) -> Result<(), WriteError> {
        let mut state = self.state();
        let display = state.displays.entry(change.owner()).or_default();
        let current = display.version_of(change.event());
        let expected = match change.expected() {
            ExpectedVersion::NoStream => None,
            ExpectedVersion::Exact(version) => Some(version),
        };
        let unchanged = (current == expected).then_some(());
        unchanged.ok_or(WriteError::Stale)?;
        let next = version(after(current));
        *display = next.map_or(*display, |next| display.with(change.event(), next));
        drop(state);
        Ok(())
    }
}

impl Preferences for InMemoryPreferences {
    fn choice(&self, owner: UserId) -> impl Future<Output = Result<Choice, PortError>> + Send {
        ready(Ok(self.current(owner)))
    }

    fn choices(
        &self,
        owner: UserId,
    ) -> impl Future<Output = Result<Vec<ChoiceChange>, PortError>> + Send {
        let made = self.state().choices.get(&owner).cloned();
        ready(Ok(made.unwrap_or_default()))
    }

    fn display(&self, owner: UserId) -> impl Future<Output = Result<Display, PortError>> + Send {
        ready(Ok(self.shown(owner)))
    }

    fn pick(&self, change: DisplayWrite) -> impl Future<Output = Result<(), WriteError>> + Send {
        ready(self.apply(change))
    }

    fn defaults(&self) -> impl Future<Output = Result<Vec<DefaultChange>, PortError>> + Send {
        let defaults = self.state().defaults.clone();
        ready(Ok(defaults))
    }

    fn write(&self, change: ChoiceWrite) -> impl Future<Output = Result<(), WriteError>> + Send {
        ready(self.append(&change))
    }

    fn record_default(
        &self,
        change: DefaultChange,
    ) -> impl Future<Output = Result<(), PortError>> + Send {
        self.state().defaults.push(change);
        ready(Ok(()))
    }
}

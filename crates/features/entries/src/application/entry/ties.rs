//! What is written and relied on together with an entry's event, and what other slices tie to
//! an entry.

use std::future::{Future, ready};

use muninn_core::event_store::{AtomicWrite, Guard, Part};

use super::EntryRequest;
use crate::application::PortError;

/// The staged events of other streams.
#[derive(Debug, Default)]
struct Parts(Vec<Part>);

/// The streams relied on.
#[derive(Debug, Default)]
struct Guards(Vec<Guard>);

/// What goes in the same transaction as an entry's event: staged events of other streams,
/// appended with it, and streams that must still be where they were seen.
#[derive(Debug, Default)]
pub struct Together {
    parts: Parts,
    guards: Guards,
}

impl Together {
    /// Also appends `part`.
    #[must_use]
    pub fn and(mut self, part: impl IntoIterator<Item = Part>) -> Self {
        self.parts.0.extend(part);
        self
    }

    /// Also relies on `guards`.
    #[must_use]
    pub fn guarded(mut self, guards: impl IntoIterator<Item = Guard>) -> Self {
        self.guards.0.extend(guards);
        self
    }

    /// The atomic append of `entry`, the staged event of the entry, and all of this.
    #[must_use]
    pub fn after(self, entry: Part) -> AtomicWrite {
        let write = AtomicWrite::new(entry).and(self.parts.0);
        write.guarded(self.guards.0)
    }
}

/// What other slices tie to an entry.
pub trait Ties: Send + Sync + 'static {
    /// What has to be appended with the void of the entry of `request`, staged. `None` when
    /// nothing is tied to it.
    fn voiding(
        &self,
        request: EntryRequest,
    ) -> impl Future<Output = Result<Option<Part>, PortError>> + Send;
}

/// Entries nothing is tied to.
#[derive(Debug, Clone, Copy, Default)]
pub struct Untied;

impl Ties for Untied {
    fn voiding(
        &self,
        _request: EntryRequest,
    ) -> impl Future<Output = Result<Option<Part>, PortError>> + Send {
        ready(Ok(None))
    }
}

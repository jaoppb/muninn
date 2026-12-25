//! Where a statement stands among the others of its card.

use muninn_core::calendar::Month;
use muninn_core::event_store::StreamVersion;

/// The months of the statements before and after one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Neighbouring {
    previous: Month,
    next: Month,
}

impl Neighbouring {
    pub(super) const fn new(previous: Month, next: Month) -> Self {
        Self { previous, next }
    }

    /// That of the statement before.
    #[must_use]
    pub const fn previous(&self) -> Month {
        self.previous
    }

    /// That of the statement after.
    #[must_use]
    pub const fn next(&self) -> Month {
        self.next
    }
}

/// Where a statement stands among the others and in its card's history.
#[derive(Debug, Clone, Copy)]
pub(super) struct Placed {
    neighbours: Neighbouring,
    version: StreamVersion,
}

impl Placed {
    pub(super) const fn new(neighbours: Neighbouring, version: StreamVersion) -> Self {
        Self {
            neighbours,
            version,
        }
    }

    pub(super) const fn neighbours(&self) -> Neighbouring {
        self.neighbours
    }

    pub(super) const fn version(&self) -> StreamVersion {
        self.version
    }
}

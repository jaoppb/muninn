//! Where time and ids come from.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::ids::IdGenerator;

use crate::clock::SystemClock;
use crate::ids::UuidV7Ids;

/// Where time and ids come from.
#[derive(Clone)]
pub struct Sources {
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGenerator>,
}

impl fmt::Debug for Sources {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Sources").finish_non_exhaustive()
    }
}

impl Default for Sources {
    /// The system clock and UUID v7.
    fn default() -> Self {
        Self::new(SystemClock, UuidV7Ids)
    }
}

impl Sources {
    /// These sources, which tests make deterministic.
    pub fn new(clock: impl Clock + 'static, ids: impl IdGenerator + 'static) -> Self {
        Self {
            clock: Arc::new(clock),
            ids: Arc::new(ids),
        }
    }

    pub(super) fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    pub(super) fn ids(&self) -> &dyn IdGenerator {
        self.ids.as_ref()
    }
}

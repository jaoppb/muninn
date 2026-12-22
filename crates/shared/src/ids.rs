//! The id generators: UUID v7 from the clock and the system's randomness, and a counting one for
//! tests.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use muninn_core::Uuid;
use muninn_core::ids::IdGenerator;
use uuid::Builder;

/// New UUID v7s.
#[derive(Debug, Clone, Copy, Default)]
pub struct UuidV7Ids;

impl IdGenerator for UuidV7Ids {
    fn next_uuid(&self) -> Uuid {
        Uuid::now_v7()
    }
}

/// Deterministic UUID v7s for tests: the n-th one, from 1, has the timestamp n and no randomness.
/// Clones share the count.
#[derive(Debug, Clone, Default)]
pub struct SequentialIds(Arc<AtomicU64>);

impl IdGenerator for SequentialIds {
    fn next_uuid(&self) -> Uuid {
        let next = self.0.fetch_add(1, Ordering::SeqCst).saturating_add(1);
        Builder::from_unix_timestamp_millis(next, &[0; 10]).into_uuid()
    }
}

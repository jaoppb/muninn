//! A server on which every archiving happens at the same time.

use std::error::Error;
use std::sync::Arc;

use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;

use super::server::{Server, server_timed};

/// What a [`frozen`] server answers for anything archived on it.
pub const WHEN: &str = "2026-03-10T12:30:05.007Z";

/// A fresh server whose clock stands at [`WHEN`].
///
/// # Errors
///
/// When the server cannot be built or asked.
pub fn frozen(registration: Registration) -> Result<Server, Box<dyn Error>> {
    let clock = ManualClock::new(Instant::from_unix_millis(1_773_145_805_007));
    server_timed(registration, Arc::new(clock))
}

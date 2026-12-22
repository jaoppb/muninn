//! Muninn's shared infrastructure: what every feature slice and the server build on. It holds the
//! typed configuration, the tracing setup and the SQLite event store (`docs/event-store.md`).

pub mod clock;
pub mod config;
pub mod http;
pub mod ids;
pub mod store;
pub mod telemetry;

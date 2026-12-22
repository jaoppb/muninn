//! The composition root of Muninn: the HTTP router, its error bodies and the server's life cycle.

pub mod cli;
pub mod error;
pub mod health;
pub mod openapi;
pub mod read_models;
pub mod router;
pub mod serve;
pub mod startup;

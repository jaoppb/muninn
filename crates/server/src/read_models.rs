//! Every slice's read models, in one registry.

use muninn_shared::store::read_models::ReadModels;

/// The read models of this server. No slice has one yet.
#[must_use]
pub fn registry() -> ReadModels {
    ReadModels::default()
}

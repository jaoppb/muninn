//! What a session answers about the person's preferences, which another slice keeps.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_shared::http::{Failure, PreferencesResource};

use crate::domain::UserProfile;

/// The preferences, once read.
pub type PreferencesAnswer<'port> =
    Pin<Box<dyn Future<Output = Result<PreferencesResource, Failure>> + Send + 'port>>;

/// Reads the preferences a session answers with. The server implements it.
pub trait SessionPreferences: Send + Sync {
    /// Those of `user`, shown in their registration language until they choose another.
    fn preferences<'port>(&'port self, user: &'port UserProfile) -> PreferencesAnswer<'port>;
}

/// Some [`SessionPreferences`].
pub type SharedPreferences = Arc<dyn SessionPreferences>;

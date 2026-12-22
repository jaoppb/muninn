//! The keys: the master key and what it wraps or derives (`docs/event-store.md`, Personal data).

mod cipher;
mod master;
mod subkey;
mod user;

pub(super) use cipher::SecretKey;
pub use master::MasterKeyError;
pub(super) use master::{KeyFile, unlock};
pub(super) use subkey::derive;
pub use subkey::{PASSWORD_PEPPER, Subkey};
pub(super) use user::{UserKeyError, Vault, destroy, find, find_or_create};

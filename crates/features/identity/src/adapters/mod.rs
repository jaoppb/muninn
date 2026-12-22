//! The adapters of the identity ports.

mod argon2;
pub mod http;
pub mod memory;
mod random;
pub mod sqlite;

pub use self::argon2::Argon2Hasher;
pub use random::OsSecrets;

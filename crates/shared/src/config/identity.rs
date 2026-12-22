//! Who may register.

use super::error::InvalidValue;
use super::source::Source;

/// Whether people other than the first may register themselves (`MUNINN_REGISTRATION`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Registration {
    /// Only the operator creates users.
    #[default]
    Closed,
    /// Anyone who reaches the server can register.
    Open,
}

/// Settings of users and sign-in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IdentityConfig {
    registration: Registration,
}

impl IdentityConfig {
    pub(super) fn read(source: &mut Source<'_>) -> Option<Self> {
        let registration = source.optional("MUNINN_REGISTRATION", parse);
        registration.map(|registration| Self { registration })
    }

    /// The registration mode.
    #[must_use]
    pub const fn registration(&self) -> Registration {
        self.registration
    }
}

fn parse(value: &str) -> Result<Registration, InvalidValue> {
    match value {
        "closed" => Ok(Registration::Closed),
        "open" => Ok(Registration::Open),
        _ => Err(InvalidValue::Registration),
    }
}

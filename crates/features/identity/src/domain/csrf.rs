//! The per-session token a state-changing request repeats (`docs/threat-model.md`, CSRF).

use std::fmt::{self, Write as _};

fn hex(mut text: String, byte: u8) -> String {
    // Writing to a `String` cannot fail.
    let _ = write!(text, "{byte:02x}");
    text
}

/// 256 random bits, sent as lowercase hexadecimal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CsrfToken([u8; 32]);

impl CsrfToken {
    /// A token as generated or stored.
    #[must_use]
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The bytes, for storage.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The text the client holds and sends back.
    #[must_use]
    pub fn expose(&self) -> String {
        self.0.into_iter().fold(String::new(), hex)
    }
}

impl fmt::Debug for CsrfToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CsrfToken(redacted)")
    }
}

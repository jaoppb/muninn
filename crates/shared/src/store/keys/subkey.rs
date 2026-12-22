//! Keys derived from the master key with HKDF-SHA-256, one per purpose.

use std::fmt;

use hkdf::Hkdf;
use sha2::Sha256;

use super::cipher::SecretKey;

/// The label of the password pepper of the `identity` slice (ADR 0010).
pub const PASSWORD_PEPPER: &str = "muninn-password-pepper-v1";

/// A key for one purpose. It never prints.
pub struct Subkey([u8; 32]);

impl fmt::Debug for Subkey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Subkey(redacted)")
    }
}

impl Subkey {
    /// The raw bytes, for the function that needs them.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// The subkey of `master` for `label`, or `None` if HKDF refuses the length, which it never does
/// for 32 bytes.
pub(in super::super) fn derive(master: &SecretKey, label: &str) -> Option<Subkey> {
    let mut derived = [0; 32];
    let expander = Hkdf::<Sha256>::new(None, master.bytes());
    expander.expand(label.as_bytes(), &mut derived).ok()?;
    Some(Subkey(derived))
}

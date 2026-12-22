//! XChaCha20-Poly1305 with a fresh random nonce, stored as nonce, ciphertext and tag.

use std::fmt;

use chacha20poly1305::aead::{Aead as _, Payload};
use chacha20poly1305::{Key, KeyInit as _, XChaCha20Poly1305, XNonce};

const NONCE_LENGTH: usize = 24;

/// Why a value could not be sealed or opened.
#[derive(Debug, thiserror::Error)]
pub enum CipherError {
    /// The system gave no randomness.
    #[error("the system random source failed")]
    Random(#[source] getrandom::Error),
    /// The value cannot be encrypted.
    #[error("encryption failed")]
    Seal,
    /// The key or the associated data is wrong, or the value was altered.
    #[error("the value does not open with this key and associated data")]
    Open,
}

/// A 256-bit key. It never prints.
#[derive(Clone)]
pub(in super::super) struct SecretKey([u8; 32]);

impl fmt::Debug for SecretKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretKey(redacted)")
    }
}

impl From<[u8; 32]> for SecretKey {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl SecretKey {
    /// A new random key.
    ///
    /// # Errors
    ///
    /// When the system gives no randomness.
    pub(in super::super) fn generate() -> Result<Self, CipherError> {
        random().map(Self)
    }

    /// The raw key, for wrapping, writing and derivation.
    pub(in super::super) const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Encrypts `plaintext`, bound to `associated`.
    ///
    /// # Errors
    ///
    /// When the system gives no randomness or the value is too long.
    pub(in super::super) fn seal(
        &self,
        plaintext: &[u8],
        associated: &[u8],
    ) -> Result<Vec<u8>, CipherError> {
        let nonce: [u8; NONCE_LENGTH] = random()?;
        let message = Payload {
            msg: plaintext,
            aad: associated,
        };
        let sealed = self.cipher().encrypt(&XNonce::from(nonce), message);
        let mut stored = nonce.to_vec();
        stored.extend(sealed.map_err(|_| CipherError::Seal)?);
        Ok(stored)
    }

    /// Decrypts what [`SecretKey::seal`] stored.
    ///
    /// # Errors
    ///
    /// When the key or `associated` differs, or the stored bytes were altered.
    pub(in super::super) fn open(
        &self,
        stored: &[u8],
        associated: &[u8],
    ) -> Result<Vec<u8>, CipherError> {
        let (nonce, sealed) = stored
            .split_first_chunk::<NONCE_LENGTH>()
            .ok_or(CipherError::Open)?;
        let message = Payload {
            msg: sealed,
            aad: associated,
        };
        let opened = self.cipher().decrypt(&XNonce::from(*nonce), message);
        opened.map_err(|_| CipherError::Open)
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&Key::from(self.0))
    }
}

fn random<const N: usize>() -> Result<[u8; N], CipherError> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(CipherError::Random)?;
    Ok(bytes)
}

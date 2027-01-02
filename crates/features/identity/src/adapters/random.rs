//! Secrets from the operating system's generator.

use std::fmt::Write as _;

use muninn_core::event_store::Cause;
use sha2::{Digest as _, Sha256};
use subtle::ConstantTimeEq as _;

use crate::application::{PortError, Secrets};
use crate::domain::{CsrfMask, CsrfToken, Password, SessionToken, SetupToken, TokenDigest};

fn random<const N: usize>() -> Result<[u8; N], PortError> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|error| PortError::Failed(Cause::from(error.to_string())))?;
    Ok(bytes)
}

/// `N` random bytes as lowercase hexadecimal.
fn random_hex<const N: usize>() -> Result<String, PortError> {
    let bytes = random::<N>()?;
    Ok(bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a `String` cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    }))
}

/// The system's randomness and SHA-256.
#[derive(Debug, Clone, Copy, Default)]
pub struct OsSecrets;

impl Secrets for OsSecrets {
    fn session_token(&self) -> Result<SessionToken, PortError> {
        random_hex::<32>().map(SessionToken::new)
    }

    fn digest(&self, secret: &str) -> TokenDigest {
        TokenDigest::new(Sha256::digest(secret.as_bytes()).into())
    }

    fn csrf_token(&self) -> Result<CsrfToken, PortError> {
        random::<32>().map(CsrfToken::new)
    }

    fn csrf_mask(&self) -> Result<CsrfMask, PortError> {
        random::<32>().map(CsrfMask::new)
    }

    fn same(&self, one: &[u8], other: &[u8]) -> bool {
        one.ct_eq(other).into()
    }

    fn password(&self) -> Result<Password, PortError> {
        let text = random_hex::<16>()?;
        Password::submitted(text).ok_or_else(|| PortError::Failed("no password".into()))
    }

    fn setup_token(&self) -> Result<SetupToken, PortError> {
        random_hex::<32>().map(SetupToken::new)
    }
}

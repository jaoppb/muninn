//! Secrets from the operating system's generator.

use std::fmt::Write as _;

use muninn_core::event_store::Cause;
use sha2::{Digest as _, Sha256};

use crate::application::{PortError, Secrets};
use crate::domain::{Password, SessionToken, SetupToken, TokenDigest};

/// `N` random bytes as lowercase hexadecimal.
fn random_hex<const N: usize>() -> Result<String, PortError> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|error| PortError::Failed(Cause::from(error.to_string())))?;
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

    fn password(&self) -> Result<Password, PortError> {
        let text = random_hex::<16>()?;
        Password::submitted(text).ok_or_else(|| PortError::Failed("no password".into()))
    }

    fn setup_token(&self) -> Result<SetupToken, PortError> {
        random_hex::<32>().map(SetupToken::new)
    }
}

//! The per-session token a state-changing request repeats (`docs/threat-model.md`, CSRF).

use std::fmt::{self, Write as _};

fn hex(mut text: String, byte: u8) -> String {
    // Writing to a `String` cannot fail.
    let _ = write!(text, "{byte:02x}");
    text
}

/// The bytes written as lowercase hexadecimal, and nothing else.
fn bytes_of(text: &str) -> Option<Vec<u8>> {
    let pairs = text.as_bytes().chunks(2);
    let lowercase = |digit: &u8| matches!(digit, b'0'..=b'9' | b'a'..=b'f');
    pairs
        .map(|pair| {
            let digits = (pair.len() == 2 && pair.iter().all(lowercase)).then_some(pair)?;
            u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()
        })
        .collect()
}

fn xor(one: &[u8; 32], other: &[u8; 32]) -> [u8; 32] {
    let mut mixed = *one;
    mixed
        .iter_mut()
        .zip(other)
        .for_each(|(byte, with)| *byte ^= with);
    mixed
}

/// Random bytes that hide a token in one answer.
#[derive(Clone, Copy)]
pub struct CsrfMask([u8; 32]);

impl CsrfMask {
    /// A mask as generated.
    #[must_use]
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl fmt::Debug for CsrfMask {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CsrfMask(redacted)")
    }
}

/// 256 random bits. The client only ever holds them masked, so that compressed answers do not
/// repeat them (BREACH).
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

    /// The text the client holds and sends back: the mask, then the token under it, as 128
    /// lowercase hexadecimal digits.
    #[must_use]
    pub fn masked(&self, mask: CsrfMask) -> String {
        let hidden = xor(&self.0, &mask.0);
        mask.0.into_iter().chain(hidden).fold(String::new(), hex)
    }

    /// The token under a masked text, or nothing when the text is not one.
    #[must_use]
    pub fn unmasked(text: &str) -> Option<Self> {
        let bytes = bytes_of(text)?;
        let (mask, hidden) = bytes.split_at_checked(32)?;
        let mask = <[u8; 32]>::try_from(mask).ok()?;
        let hidden = <[u8; 32]>::try_from(hidden).ok()?;
        Some(Self(xor(&hidden, &mask)))
    }
}

impl fmt::Debug for CsrfToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CsrfToken(redacted)")
    }
}

//! Server-side sessions: what is kept of a token and how long it lives.

use std::fmt;

use muninn_core::calendar::Instant;
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;

use super::CsrfToken;

const DAY: i64 = 24 * 60 * 60 * 1000;

/// A session ends after this long without use.
const IDLE_LIMIT: i64 = 14 * DAY;

/// A session ends this long after sign-in, used or not.
const ABSOLUTE_LIMIT: i64 = 90 * DAY;

/// The secret a browser holds. Only its digest is stored.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionToken(String);

impl SessionToken {
    /// How long a browser needs to keep it, in seconds.
    pub const LIFETIME_SECONDS: i64 = ABSOLUTE_LIMIT / 1000;

    /// A token as generated or received.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }

    /// The text, for the cookie.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SessionToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SessionToken(redacted)")
    }
}

/// The secret that lets the first user register.
#[derive(Clone, PartialEq, Eq)]
pub struct SetupToken(String);

impl SetupToken {
    /// A token as generated or received.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }

    /// The text, for printing once and for comparing.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SetupToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SetupToken(redacted)")
    }
}

/// The SHA-256 of a session token.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TokenDigest([u8; 32]);

impl TokenDigest {
    /// A digest as computed or stored.
    #[must_use]
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for TokenDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TokenDigest(redacted)")
    }
}

/// What recognises a session: the digest of the cookie's token, and the CSRF token its
/// state-changing requests repeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionKeys {
    digest: TokenDigest,
    csrf: CsrfToken,
}

impl SessionKeys {
    /// These two.
    #[must_use]
    pub const fn new(digest: TokenDigest, csrf: CsrfToken) -> Self {
        Self { digest, csrf }
    }
}

/// One sign-in of one user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    user: UserId,
    keys: SessionKeys,
    opened: Instant,
    seen: Instant,
}

impl Session {
    /// A session opened now.
    #[must_use]
    pub const fn open(user: UserId, keys: SessionKeys, now: Instant) -> Self {
        Self {
            user,
            keys,
            opened: now,
            seen: now,
        }
    }

    /// The same session last used at `seen`.
    #[must_use]
    pub const fn seen_at(mut self, seen: Instant) -> Self {
        self.seen = seen;
        self
    }

    /// Whether it is within both limits at `now`.
    #[must_use]
    pub const fn is_live(&self, now: Instant) -> bool {
        let idle = now.unix_millis().saturating_sub(self.seen.unix_millis());
        let age = now.unix_millis().saturating_sub(self.opened.unix_millis());
        idle < IDLE_LIMIT && age < ABSOLUTE_LIMIT
    }

    /// Who signed in.
    #[must_use]
    pub const fn user(&self) -> UserId {
        self.user
    }

    /// The digest of its token.
    #[must_use]
    pub const fn digest(&self) -> TokenDigest {
        self.keys.digest
    }

    /// The token its state-changing requests carry.
    #[must_use]
    pub const fn csrf(&self) -> CsrfToken {
        self.keys.csrf
    }

    /// When the person signed in.
    #[must_use]
    pub const fn opened(&self) -> Instant {
        self.opened
    }

    /// When it was last used.
    #[must_use]
    pub const fn seen(&self) -> Instant {
        self.seen
    }
}

impl Owned for Session {
    fn owner(&self) -> UserId {
        self.user
    }
}

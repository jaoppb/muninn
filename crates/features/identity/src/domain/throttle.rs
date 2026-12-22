//! How often sign-in and registration may be tried (`docs/threat-model.md`, Rate limiting).
//! Attempts are slowed, never locked out.

use muninn_core::calendar::Instant;

const MINUTE: i64 = 60 * 1000;

/// The longest an email ever waits.
const LONGEST_EMAIL_WAIT: i64 = 15 * MINUTE;

/// The address a limit counts, as sixteen bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClientKey([u8; 16]);

impl ClientKey {
    /// An address or prefix as the server resolved it.
    #[must_use]
    pub const fn new(network: [u8; 16]) -> Self {
        Self(network)
    }
}

/// How long until the next attempt is heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Wait(i64);

impl Wait {
    /// Whole seconds, rounded up, never zero.
    #[must_use]
    pub const fn seconds(self) -> u64 {
        self.0.unsigned_abs().div_ceil(1000)
    }
}

/// What is being counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// Failed sign-ins from one address: 10 per 15 minutes.
    ClientSignIn,
    /// Failed sign-ins for one email: 5 per 15 minutes, then a wait that doubles.
    EmailSignIn,
    /// Registrations from one address: 5 per hour.
    ClientRegistration,
}

impl Limit {
    const fn allowed(self) -> u32 {
        match self {
            Self::ClientSignIn => 10,
            Self::EmailSignIn | Self::ClientRegistration => 5,
        }
    }

    const fn window(self) -> i64 {
        match self {
            Self::ClientSignIn | Self::EmailSignIn => 15 * MINUTE,
            Self::ClientRegistration => 60 * MINUTE,
        }
    }
}

/// 1, 2, 4, 8 and then 15 minutes for the failures from the fifth on.
fn email_wait(attempts: u32) -> i64 {
    let doublings = attempts.saturating_sub(Limit::EmailSignIn.allowed());
    let factor = 1_i64.checked_shl(doublings.min(4)).unwrap_or(i64::MAX);
    MINUTE.saturating_mul(factor).min(LONGEST_EMAIL_WAIT)
}

const fn after(start: Instant, millis: i64) -> Instant {
    Instant::from_unix_millis(start.unix_millis().saturating_add(millis))
}

/// How many attempts a key has made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Attempts(u32);

/// The attempts counted for one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    limit: Limit,
    attempts: Attempts,
    started: Instant,
    blocked: Instant,
}

impl Tally {
    /// Nothing counted yet, from `now`.
    #[must_use]
    pub const fn new(limit: Limit, now: Instant) -> Self {
        Self {
            limit,
            attempts: Attempts(0),
            started: now,
            blocked: now,
        }
    }

    /// How long this key has to wait at `now`, if it does.
    #[must_use]
    pub fn wait(&self, now: Instant) -> Option<Wait> {
        let left = self.blocked.unix_millis().saturating_sub(now.unix_millis());
        (left > 0).then_some(Wait(left))
    }

    /// Whether it can be forgotten.
    #[must_use]
    pub fn expired(&self, now: Instant) -> bool {
        let from = self.slowed_until().unwrap_or(self.started);
        now >= after(from, self.limit.window())
    }

    /// An email that has been made to wait is remembered for a window after the wait.
    fn slowed_until(&self) -> Option<Instant> {
        let slowed = self.limit == Limit::EmailSignIn && self.full();
        slowed.then_some(self.blocked)
    }

    const fn full(&self) -> bool {
        self.attempts.0 >= self.limit.allowed()
    }

    fn until(&self, now: Instant) -> Instant {
        match self.limit {
            Limit::EmailSignIn => after(now, email_wait(self.attempts.0)),
            _ => after(self.started, self.limit.window()),
        }
    }

    /// One more attempt at `now`.
    pub fn count(&mut self, now: Instant) {
        self.attempts = Attempts(self.attempts.0.saturating_add(1));
        let blocked = self.full().then(|| self.until(now));
        self.blocked = blocked.unwrap_or(self.blocked);
    }

    /// Takes back an attempt that turned out not to be a failure.
    pub fn refund(&mut self) {
        self.attempts = Attempts(self.attempts.0.saturating_sub(1));
        let open = (!self.full()).then_some(self.started);
        self.blocked = open.unwrap_or(self.blocked);
    }
}

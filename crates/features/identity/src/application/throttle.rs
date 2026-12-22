//! The counters behind the limits: in memory, bounded, and gone at a restart.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard, PoisonError};

use muninn_core::calendar::Instant;

use crate::domain::{ClientKey, Limit, Tally, TokenDigest, Wait};

/// How many keys each table holds.
const CAPACITY: usize = 10_000;

/// A tally and when it was last asked about.
#[derive(Debug, Clone, Copy)]
struct Entry {
    tally: Tally,
    used: Instant,
}

/// The least is forgotten first: one not waiting, then the one asked about longest ago.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    waiting: Option<Wait>,
    used: Instant,
}

impl Entry {
    fn rank(&self, now: Instant) -> Rank {
        Rank {
            waiting: self.tally.wait(now),
            used: self.used,
        }
    }
}

/// How many keys a table holds.
#[derive(Debug, Clone, Copy)]
struct Capacity(usize);

#[derive(Debug)]
struct Entries<K>(HashMap<K, Entry>);

impl<K: Copy + Eq + Hash> Entries<K> {
    fn forget_one(&mut self, capacity: Capacity, now: Instant) {
        self.0.retain(|_, entry| !entry.tally.expired(now));
        let full = self.0.len() >= capacity.0;
        let ranked = self.0.iter().filter(|_| full);
        let oldest = ranked.min_by_key(|(_, entry)| entry.rank(now));
        let oldest = oldest.map(|(key, _)| *key);
        oldest.and_then(|key| self.0.remove(&key));
    }
}

/// The entries of one limit.
#[derive(Debug)]
struct Table<K> {
    limit: Limit,
    capacity: Capacity,
    entries: Entries<K>,
}

impl<K: Copy + Eq + Hash> Table<K> {
    fn new(limit: Limit, capacity: Capacity) -> Self {
        Self {
            limit,
            capacity,
            entries: Entries(HashMap::new()),
        }
    }

    fn tally(&self, key: K, now: Instant) -> Option<Tally> {
        let found = self.entries.0.get(&key).map(|entry| entry.tally);
        found.filter(|tally| !tally.expired(now))
    }

    fn wait(&self, key: K, now: Instant) -> Option<Wait> {
        self.tally(key, now).and_then(|tally| tally.wait(now))
    }

    /// Frees a place for `key` if it is new and there is none.
    fn make_room(&mut self, key: K, now: Instant) {
        let full = !self.entries.0.contains_key(&key) && self.entries.0.len() >= self.capacity.0;
        full.then(|| self.entries.forget_one(self.capacity, now));
    }

    fn count(&mut self, key: K, now: Instant) {
        let fresh = Tally::new(self.limit, now);
        let mut tally = self.tally(key, now).unwrap_or(fresh);
        tally.count(now);
        self.make_room(key, now);
        self.entries.0.insert(key, Entry { tally, used: now });
    }

    fn refund(&mut self, key: K) {
        self.entries
            .0
            .entry(key)
            .and_modify(|entry| entry.tally.refund());
    }

    fn forget(&mut self, key: K) {
        self.entries.0.remove(&key);
    }
}

/// Whose sign-in is being tried: from where, and for which email.
#[derive(Debug, Clone, Copy)]
pub struct Keys {
    client: ClientKey,
    email: TokenDigest,
}

impl Keys {
    /// The digest stands for the submitted email, whether or not a user has it.
    #[must_use]
    pub const fn new(client: ClientKey, email: TokenDigest) -> Self {
        Self { client, email }
    }
}

#[derive(Debug)]
struct Tables {
    sign_ins: Table<ClientKey>,
    emails: Table<TokenDigest>,
    registrations: Table<ClientKey>,
}

/// Every limit's counters.
#[derive(Debug)]
pub struct Throttle(Mutex<Tables>);

impl Default for Throttle {
    fn default() -> Self {
        Self::with_capacity(CAPACITY)
    }
}

impl Throttle {
    /// Holding at most `capacity` keys for each limit.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let capacity = Capacity(capacity);
        Self(Mutex::new(Tables {
            sign_ins: Table::new(Limit::ClientSignIn, capacity),
            emails: Table::new(Limit::EmailSignIn, capacity),
            registrations: Table::new(Limit::ClientRegistration, capacity),
        }))
    }

    fn tables(&self) -> MutexGuard<'_, Tables> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lets a sign-in through and counts it as failed until told otherwise, so that attempts
    /// sent at once cannot all pass.
    ///
    /// # Errors
    ///
    /// How long to wait, when the address or the email is over its limit.
    pub fn admit_sign_in(&self, keys: Keys, now: Instant) -> Result<(), Wait> {
        let mut tables = self.tables();
        let client = tables.sign_ins.wait(keys.client, now);
        let email = tables.emails.wait(keys.email, now);
        client.max(email).map_or(Ok(()), Err)?;
        tables.sign_ins.count(keys.client, now);
        tables.emails.count(keys.email, now);
        drop(tables);
        Ok(())
    }

    /// Clears the email and takes the attempt back from the address.
    pub fn succeeded(&self, keys: Keys) {
        let mut tables = self.tables();
        tables.sign_ins.refund(keys.client);
        tables.emails.forget(keys.email);
    }

    /// Takes back an attempt the server could not judge.
    pub fn unjudged(&self, keys: Keys) {
        let mut tables = self.tables();
        tables.sign_ins.refund(keys.client);
        tables.emails.refund(keys.email);
    }

    /// Counts a registration attempt.
    ///
    /// # Errors
    ///
    /// How long to wait, when the address is over its limit.
    pub fn admit_registration(&self, client: ClientKey, now: Instant) -> Result<(), Wait> {
        let mut tables = self.tables();
        let wait = tables.registrations.wait(client, now);
        wait.map_or(Ok(()), Err)?;
        tables.registrations.count(client, now);
        drop(tables);
        Ok(())
    }
}

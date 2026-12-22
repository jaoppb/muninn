//! The in-memory fake of the identity ports: queries fold the in-memory events.

mod sessions;
mod users;

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::calendar::Instant;
use muninn_core::ids::UserId;
use muninn_shared::store::events::MemoryEventStream;

use crate::application::{Rehash, Verified};
use crate::domain::{PasswordHash, Session, TokenDigest, User};

#[derive(Default)]
struct Tables {
    /// Every registered user, in order.
    users: Vec<UserId>,
    credentials: HashMap<UserId, PasswordHash>,
    sessions: HashMap<TokenDigest, Session>,
}

impl Tables {
    fn add(&mut self, user: UserId, hash: PasswordHash) {
        self.users.push(user);
        self.credentials.insert(user, hash);
    }

    fn replace(&mut self, user: UserId, hash: PasswordHash) {
        self.credentials.insert(user, hash);
        self.sessions.retain(|_, session| session.user() != user);
    }

    fn rehash(&mut self, rehash: &Rehash) {
        let stored = self.credentials.get_mut(&rehash.user());
        replace_if_unchanged(stored, rehash);
    }

    fn open(&mut self, verified: &Verified) -> bool {
        let session = verified.session();
        let current = self.credentials.get(&session.user()) == Some(verified.hash());
        current
            .then(|| self.sessions.insert(session.digest(), session))
            .flatten();
        current
    }

    fn touch(&mut self, digest: TokenDigest, seen: Instant) {
        let session = self.sessions.get_mut(&digest);
        see(session, seen);
    }
}

fn replace_if_unchanged(stored: Option<&mut PasswordHash>, rehash: &Rehash) {
    if let Some(stored) = stored.filter(|stored| *stored == rehash.old()) {
        stored.clone_from(rehash.replacement());
    }
}

const fn see(session: Option<&mut Session>, seen: Instant) {
    if let Some(session) = session {
        *session = session.seen_at(seen);
    }
}

/// Users and sessions in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryIdentity {
    events: MemoryEventStream<User>,
    tables: Arc<Mutex<Tables>>,
}

impl fmt::Debug for MemoryIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryIdentity")
    }
}

impl MemoryIdentity {
    fn tables(&self) -> MutexGuard<'_, Tables> {
        self.tables.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

//! What the use cases hand to the ports.

use muninn_core::event_store::EventContext;
use muninn_core::ids::UserId;

use crate::domain::{PasswordHash, Registered, Session, UserProfile};

/// A user about to exist.
#[derive(Debug, Clone)]
pub struct NewUser {
    /// Their id.
    user_id: UserId,
    /// What the event records.
    registered: Registered,
    /// Their password, hashed.
    hash: PasswordHash,
    /// Who caused it and when.
    context: EventContext,
}

impl NewUser {
    /// The user `registered` under `context`, whose actor is the new user.
    #[must_use]
    pub const fn new(registered: Registered, hash: PasswordHash, context: EventContext) -> Self {
        Self {
            user_id: context.actor(),
            registered,
            hash,
            context,
        }
    }

    /// Their id.
    #[must_use]
    pub const fn user_id(&self) -> UserId {
        self.user_id
    }

    /// What the event records.
    #[must_use]
    pub const fn registered(&self) -> &Registered {
        &self.registered
    }

    /// Their password hash.
    #[must_use]
    pub const fn hash(&self) -> &PasswordHash {
        &self.hash
    }

    /// The event's metadata.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// A new password for a user, which ends their sessions.
#[derive(Debug, Clone)]
pub struct PasswordChange {
    user: UserProfile,
    hash: PasswordHash,
    context: EventContext,
}

impl PasswordChange {
    /// Gives `user` the password behind `hash`.
    #[must_use]
    pub const fn new(user: UserProfile, hash: PasswordHash, context: EventContext) -> Self {
        Self {
            user,
            hash,
            context,
        }
    }

    /// The user as last read.
    #[must_use]
    pub const fn user(&self) -> &UserProfile {
        &self.user
    }

    /// The new hash.
    #[must_use]
    pub const fn hash(&self) -> &PasswordHash {
        &self.hash
    }

    /// The event's metadata.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// A stored hash to replace with a stronger one of the same password.
#[derive(Debug, Clone)]
pub struct Rehash {
    user: UserId,
    old: PasswordHash,
    new: PasswordHash,
}

impl Rehash {
    /// Replaces `old` with `new` for `user`.
    #[must_use]
    pub const fn new(user: UserId, old: PasswordHash, new: PasswordHash) -> Self {
        Self { user, old, new }
    }

    /// Whose hash.
    #[must_use]
    pub const fn user(&self) -> UserId {
        self.user
    }

    /// What must still be stored.
    #[must_use]
    pub const fn old(&self) -> &PasswordHash {
        &self.old
    }

    /// What replaces it.
    #[must_use]
    pub const fn replacement(&self) -> &PasswordHash {
        &self.new
    }
}

/// A session and the hash the password was checked against.
#[derive(Debug, Clone)]
pub struct Verified {
    session: Session,
    hash: PasswordHash,
}

impl Verified {
    /// `session`, opened after checking `hash`.
    #[must_use]
    pub const fn new(session: Session, hash: PasswordHash) -> Self {
        Self { session, hash }
    }

    /// The session to store.
    #[must_use]
    pub const fn session(&self) -> Session {
        self.session
    }

    /// The hash that must still be the user's.
    #[must_use]
    pub const fn hash(&self) -> &PasswordHash {
        &self.hash
    }
}

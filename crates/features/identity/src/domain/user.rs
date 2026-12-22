//! The user aggregate. Its events carry no secret.

use muninn_core::event_store::{Aggregate, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::ownership::Owned;

use super::{Email, Locale};

/// What a registration records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registered {
    email: Email,
    locale: Locale,
}

impl Registered {
    /// A user with this sign-in name and language.
    #[must_use]
    pub const fn new(email: Email, locale: Locale) -> Self {
        Self { email, locale }
    }

    /// The sign-in name.
    #[must_use]
    pub const fn email(&self) -> &Email {
        &self.email
    }

    /// The person's language.
    #[must_use]
    pub const fn locale(&self) -> Locale {
        self.locale
    }
}

/// What happened to a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserEvent {
    /// The user came to exist.
    Registered(Registered),
    /// The operator set a new password.
    PasswordReset,
}

/// A history that cannot be folded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum UserError {
    /// Something happened before the registration.
    #[error("the user was never registered")]
    Unregistered,
    /// A second registration.
    #[error("the user is already registered")]
    RegisteredTwice,
}

/// A user as folded from their events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User(Registered);

impl User {
    /// What they registered with.
    #[must_use]
    pub const fn registration(&self) -> &Registered {
        &self.0
    }
}

impl Aggregate for User {
    type Identity = UserId;
    type Event = UserEvent;
    type Error = UserError;

    const STREAM_TYPE: &'static str = "identity.user";

    fn apply(state: Option<Self>, event: &UserEvent) -> Result<Self, UserError> {
        match (state, event) {
            (None, UserEvent::Registered(registered)) => Ok(Self(registered.clone())),
            (None, UserEvent::PasswordReset) => Err(UserError::Unregistered),
            (Some(_), UserEvent::Registered(_)) => Err(UserError::RegisteredTwice),
            (Some(user), UserEvent::PasswordReset) => Ok(user),
        }
    }
}

/// A user as read back: who they are and the version of their stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfile {
    user_id: UserId,
    registered: Registered,
    version: StreamVersion,
}

impl UserProfile {
    /// The user `id` at `version`.
    #[must_use]
    pub const fn new(user_id: UserId, registered: Registered, version: StreamVersion) -> Self {
        Self {
            user_id,
            registered,
            version,
        }
    }

    /// Their id.
    #[must_use]
    pub const fn user_id(&self) -> UserId {
        self.user_id
    }

    /// Their sign-in name and language.
    #[must_use]
    pub const fn registered(&self) -> &Registered {
        &self.registered
    }

    /// The version of their stream.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

/// A profile belongs to the user it describes.
impl Owned for UserProfile {
    fn owner(&self) -> UserId {
        self.user_id()
    }
}

//! The identity use cases over one repository and one hasher.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::EventContext;
use muninn_core::ids::{CorrelationId, IdGenerator, UserId};
use tokio::sync::Mutex;

use super::error::PortError;
use super::ports::{Hasher, Secrets};
use super::register::RegistrationMode;
use super::throttle::Throttle;
use crate::domain::{PasswordHash, SetupToken};

/// Time, ids and randomness.
#[derive(Clone)]
pub struct Tools {
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGenerator>,
    secrets: Arc<dyn Secrets>,
}

impl fmt::Debug for Tools {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Tools").finish_non_exhaustive()
    }
}

impl Tools {
    /// These sources.
    #[must_use]
    pub fn new(
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        secrets: Arc<dyn Secrets>,
    ) -> Self {
        Self {
            clock,
            ids,
            secrets,
        }
    }

    pub(super) fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    pub(super) fn secrets(&self) -> &dyn Secrets {
        self.secrets.as_ref()
    }

    /// A new user id.
    pub(super) fn new_user_id(&self) -> UserId {
        UserId::from(self.ids.next_uuid())
    }

    /// The context of an event `actor` causes now.
    pub(super) fn context(&self, actor: UserId, correlation: CorrelationId) -> EventContext {
        EventContext::new(actor, self.clock.now(), correlation)
    }

    /// A correlation id for work that no request started.
    pub(super) fn correlation(&self) -> CorrelationId {
        CorrelationId::from(self.ids.next_uuid())
    }
}

/// Who may register: the mode, and the token the first user needs.
#[derive(Debug)]
pub(super) struct Gate {
    mode: RegistrationMode,
    setup: Mutex<Option<SetupToken>>,
    throttle: Throttle,
}

impl Gate {
    pub(super) const fn mode(&self) -> RegistrationMode {
        self.mode
    }

    pub(super) const fn setup(&self) -> &Mutex<Option<SetupToken>> {
        &self.setup
    }

    pub(super) const fn throttle(&self) -> &Throttle {
        &self.throttle
    }
}

/// The identity slice's use cases.
#[derive(Debug)]
pub struct Identity<R, H> {
    repository: R,
    passwords: Passwords<H>,
    tools: Tools,
    gate: Gate,
}

/// The hasher, and a hash nobody's password matches: verifying against it makes an unknown email
/// cost what a known one does.
#[derive(Debug)]
pub(super) struct Passwords<H> {
    hasher: H,
    decoy: PasswordHash,
}

impl<H> Passwords<H> {
    pub(super) const fn hasher(&self) -> &H {
        &self.hasher
    }

    pub(super) const fn decoy(&self) -> &PasswordHash {
        &self.decoy
    }
}

/// How the use cases behave.
#[derive(Debug, Clone)]
pub struct Settings {
    tools: Tools,
    mode: RegistrationMode,
}

impl Settings {
    /// `mode` decides who may register after the first user.
    #[must_use]
    pub const fn new(tools: Tools, mode: RegistrationMode) -> Self {
        Self { tools, mode }
    }
}

impl<R, H: Hasher> Identity<R, H> {
    /// The use cases, after hashing the decoy.
    ///
    /// # Errors
    ///
    /// When no randomness or hash can be had.
    pub async fn new(repository: R, hasher: H, settings: Settings) -> Result<Self, PortError> {
        let Settings { tools, mode } = settings;
        let decoy = hasher.hash(tools.secrets().password()?).await?;
        Ok(Self {
            repository,
            passwords: Passwords { hasher, decoy },
            tools,
            gate: Gate {
                mode,
                setup: Mutex::new(None),
                throttle: Throttle::default(),
            },
        })
    }
}

impl<R, H> Identity<R, H> {
    pub(super) const fn passwords(&self) -> &Passwords<H> {
        &self.passwords
    }

    pub(super) const fn tools(&self) -> &Tools {
        &self.tools
    }

    pub(super) const fn gate(&self) -> &Gate {
        &self.gate
    }

    /// The repository, for contract tests and composition.
    #[must_use]
    pub const fn repository(&self) -> &R {
        &self.repository
    }
}

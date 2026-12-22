//! Self-registration, and the setup token that guards the first one.

use muninn_core::ids::{CorrelationId, UserId};

use super::error::{IdentityError, PortError, RegisterError};
use super::ports::{Hasher, Users};
use super::requests::NewUser;
use super::service::Identity;
use crate::domain::{
    ClientKey, Email, Locale, Password, Proposal, Registered, SetupToken, UserProfile,
};

/// Whether people other than the first may register themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationMode {
    /// Only the operator creates users.
    Closed,
    /// Anyone can register.
    Open,
}

/// What a person signs up with.
#[derive(Debug, Clone)]
pub struct Credentials {
    email: Email,
    password: Proposal,
}

impl Credentials {
    /// The password is checked against the rules when registering.
    #[must_use]
    pub const fn new(email: Email, password: Proposal) -> Self {
        Self { email, password }
    }
}

/// The client's UUID v7 for the new user and the request that asks for them.
#[derive(Debug, Clone, Copy)]
pub struct Origin {
    user_id: UserId,
    correlation: CorrelationId,
}

impl Origin {
    /// The user `id`, asked for by the request `correlation`.
    #[must_use]
    pub const fn new(user_id: UserId, correlation: CorrelationId) -> Self {
        Self {
            user_id,
            correlation,
        }
    }
}

/// A request to register.
#[derive(Debug, Clone)]
pub struct Registration {
    origin: Origin,
    credentials: Credentials,
    locale: Locale,
    token: Option<SetupToken>,
}

impl Registration {
    /// A request without a setup token.
    #[must_use]
    pub const fn new(origin: Origin, credentials: Credentials, locale: Locale) -> Self {
        Self {
            origin,
            credentials,
            locale,
            token: None,
        }
    }

    /// The same request with the token needed while no user exists.
    #[must_use]
    pub fn with_token(mut self, token: Option<SetupToken>) -> Self {
        self.token = token;
        self
    }
}

impl<R: Users, H: Hasher> Identity<R, H> {
    /// The token the first registration needs, or `None` once a user exists.
    ///
    /// # Errors
    ///
    /// When the users cannot be read or there is no randomness.
    pub async fn issue_setup_token(&self) -> Result<Option<SetupToken>, PortError> {
        match self.repository().any().await?.then_some(()) {
            Some(()) => Ok(None),
            None => self.new_setup_token().await.map(Some),
        }
    }

    async fn new_setup_token(&self) -> Result<SetupToken, PortError> {
        let token = self.tools().secrets().setup_token()?;
        *self.gate().setup().lock().await = Some(token.clone());
        Ok(token)
    }

    /// Counts a registration attempt against the client's limit.
    ///
    /// # Errors
    ///
    /// [`IdentityError::Throttled`] when the client is over it.
    pub fn admit_registration(&self, client: ClientKey) -> Result<(), IdentityError> {
        let now = self.tools().clock().now();
        let admitted = self.gate().throttle().admit_registration(client, now);
        admitted.map_err(IdentityError::Throttled)
    }

    /// Registers a user.
    ///
    /// # Errors
    ///
    /// When registration is not allowed, a rule is broken, or the id or email is taken.
    pub async fn register(&self, request: Registration) -> Result<UserProfile, IdentityError> {
        match (self.repository().any().await?, self.gate().mode()) {
            (false, _) => self.register_first(request).await,
            (true, RegistrationMode::Open) => self.create(request).await,
            (true, RegistrationMode::Closed) => Err(IdentityError::RegistrationClosed),
        }
    }

    /// Holds the token while registering, so only one first user can use it.
    async fn register_first(&self, request: Registration) -> Result<UserProfile, IdentityError> {
        let mut setup = self.gate().setup().lock().await;
        let secrets = self.tools().secrets();
        let digest = |token: &SetupToken| secrets.digest(token.expose());
        let expected = setup.as_ref().map(digest);
        let given = request.token.as_ref().map(digest);
        (expected.is_some() && expected == given)
            .then_some(())
            .ok_or(IdentityError::InvalidSetupToken)?;
        let user = self.create(request).await?;
        *setup = None;
        drop(setup);
        Ok(user)
    }

    async fn create(&self, request: Registration) -> Result<UserProfile, IdentityError> {
        let Origin {
            user_id,
            correlation,
        } = request.origin;
        let Credentials { email, password } = request.credentials;
        let password = Password::chosen(password, &email)?;
        self.ensure_free(user_id, &email).await?;
        let registered = Registered::new(email, request.locale);
        let hash = self.passwords().hasher().hash(password).await?;
        let context = self.tools().context(user_id, correlation);
        let user = NewUser::new(registered, hash, context);
        self.store(user).await
    }

    async fn ensure_free(&self, user_id: UserId, email: &Email) -> Result<(), IdentityError> {
        let same_id = self.repository().by_id(user_id).await?;
        same_id
            .is_none()
            .then_some(())
            .ok_or(RegisterError::IdTaken)?;
        let same_email = self.repository().by_email(email).await?;
        same_email
            .is_none()
            .then_some(())
            .ok_or(RegisterError::EmailTaken)?;
        Ok(())
    }

    pub(super) async fn store(&self, user: NewUser) -> Result<UserProfile, IdentityError> {
        let profile = UserProfile::new(
            user.user_id(),
            user.registered().clone(),
            muninn_core::event_store::StreamVersion::FIRST,
        );
        self.repository().register(user).await?;
        Ok(profile)
    }
}

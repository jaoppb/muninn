//! [`Users`] by folding the events.

use std::future::{Future, ready};

use muninn_core::event_store::{
    Aggregate as _, EventStream as _, ExpectedVersion, LoadError, LoadedStream, NonEmpty,
    StreamRef, StreamWrite,
};
use muninn_core::ids::UserId;

use super::MemoryIdentity;
use crate::application::{NewUser, PasswordChange, PortError, RegisterError, Rehash, Users};
use crate::domain::{Email, PasswordHash, User, UserEvent, UserProfile};

fn failed(error: impl Into<muninn_core::event_store::Cause>) -> PortError {
    PortError::Failed(error.into())
}

impl MemoryIdentity {
    async fn folded(&self, user_id: UserId) -> Result<Option<UserProfile>, PortError> {
        let loaded = self.events.load(StreamRef::new(user_id, user_id)).await;
        match loaded {
            Err(LoadError::NotFound) => Ok(None),
            other => other
                .map_err(failed)
                .and_then(|stream| profile(user_id, stream)),
        }
    }
}

fn profile(user_id: UserId, stream: LoadedStream<User>) -> Result<Option<UserProfile>, PortError> {
    let version = stream.version();
    let events = stream.into_events();
    let user = User::fold(&events).map_err(failed)?;
    Ok(user.map(|user| UserProfile::new(user_id, user.registration().clone(), version)))
}

async fn first_with(
    identity: &MemoryIdentity,
    email: &Email,
) -> Result<Option<UserProfile>, PortError> {
    let mut users = identity.tables().users.clone().into_iter();
    let mut found = None;
    while let (None, Some(user_id)) = (&found, users.next()) {
        let user = identity.folded(user_id).await?;
        found = user.filter(|user| user.registered().email() == email);
    }
    Ok(found)
}

impl Users for MemoryIdentity {
    async fn by_email(&self, email: &Email) -> Result<Option<UserProfile>, PortError> {
        first_with(self, email).await
    }

    async fn by_id(&self, user_id: UserId) -> Result<Option<UserProfile>, PortError> {
        self.folded(user_id).await
    }

    fn any(&self) -> impl Future<Output = Result<bool, PortError>> + Send {
        ready(Ok(!self.tables().users.is_empty()))
    }

    async fn register(&self, user: NewUser) -> Result<(), RegisterError> {
        let taken = self.by_email(user.registered().email()).await?.is_some();
        (!taken).then_some(()).ok_or(RegisterError::EmailTaken)?;
        let user_id = user.user_id();
        let events = NonEmpty::new(UserEvent::Registered(user.registered().clone()));
        let write = StreamWrite::new(ExpectedVersion::NoStream, events, user.context());
        let appended = self
            .events
            .append(StreamRef::new(user_id, user_id), write)
            .await;
        appended.map_err(|_| RegisterError::IdTaken)?;
        self.tables().add(user_id, user.hash().clone());
        Ok(())
    }

    async fn change_password(&self, change: PasswordChange) -> Result<(), PortError> {
        let user_id = change.user().user_id();
        let expected = ExpectedVersion::Exact(change.user().version());
        let events = NonEmpty::new(UserEvent::PasswordReset);
        let write = StreamWrite::new(expected, events, change.context());
        let appended = self
            .events
            .append(StreamRef::new(user_id, user_id), write)
            .await;
        appended.map_err(failed)?;
        self.tables().replace(user_id, change.hash().clone());
        Ok(())
    }

    fn password_of(
        &self,
        user_id: UserId,
    ) -> impl Future<Output = Result<Option<PasswordHash>, PortError>> + Send {
        ready(Ok(self.tables().credentials.get(&user_id).cloned()))
    }

    fn rehash(&self, rehash: Rehash) -> impl Future<Output = Result<(), PortError>> + Send {
        self.tables().rehash(&rehash);
        ready(Ok(()))
    }
}

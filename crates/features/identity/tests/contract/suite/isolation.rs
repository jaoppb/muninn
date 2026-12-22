//! The isolation contract of `muninn-core`, on the one record identity names by id: a user's own
//! profile.

use muninn_core::calendar::Instant;
use muninn_core::event_store::{Cause, EventContext};
use muninn_core::ids::{CorrelationId, IdGenerator as _, UserId};
use muninn_core::ownership::owned_by;
use muninn_core::testing::isolation::{Subject, check};
use muninn_identity::adapters::memory::MemoryIdentity;
use muninn_identity::application::{NewUser, PasswordChange, Users};
use muninn_identity::domain::{Locale, Registered, UserProfile};
use muninn_shared::ids::UuidV7Ids;

use super::support::{email, hash, run, sqlite};

struct Profiles<R>(R);

fn context(actor: UserId) -> EventContext {
    let correlation: CorrelationId = UuidV7Ids.generate();
    EventContext::new(actor, Instant::from_unix_millis(1), correlation)
}

impl<R: Users> Profiles<R> {
    async fn own(&self, actor: UserId, record: UserId) -> Result<Option<UserProfile>, Cause> {
        Ok(owned_by(self.0.by_id(record).await?, actor))
    }

    async fn rewrite(&self, actor: UserId, user: UserProfile) -> Result<(), Cause> {
        let change = PasswordChange::new(user, hash("second"), context(actor));
        Ok(self.0.change_password(change).await?)
    }
}

impl<R: Users> Subject for Profiles<R> {
    type Key = UserId;
    type Answer = Option<UserProfile>;

    async fn create(&self, owner: UserId) -> Result<UserId, Cause> {
        let address = email(&format!("{owner}@example.org"))?;
        let registered = Registered::new(address, Locale::English);
        let user = NewUser::new(registered, hash("first"), context(owner));
        self.0.register(user).await?;
        Ok(owner)
    }

    fn missing(&self) -> UserId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: UserId) -> Result<Self::Answer, Cause> {
        self.own(actor, record).await
    }

    async fn change(&self, actor: UserId, record: UserId) -> Result<Self::Answer, Cause> {
        let found = self.own(actor, record).await?;
        match found.clone() {
            Some(user) => self.rewrite(actor, user).await,
            None => Ok(()),
        }?;
        Ok(found)
    }

    async fn list(&self, actor: UserId) -> Result<Vec<UserId>, Cause> {
        let own = self.own(actor, actor).await?;
        Ok(own.map(|user| user.user_id()).into_iter().collect())
    }
}

#[test]
fn users_in_memory_keep_to_themselves() {
    let subject = Profiles(MemoryIdentity::default());
    let outcome = run(check(&subject, UuidV7Ids.generate(), UuidV7Ids.generate()));
    outcome.unwrap().unwrap();
}

#[test]
fn users_on_sqlite_keep_to_themselves() {
    let subject = Profiles(sqlite().unwrap());
    let outcome = run(check(&subject, UuidV7Ids.generate(), UuidV7Ids.generate()));
    outcome.unwrap().unwrap();
}

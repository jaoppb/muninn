//! [`Users`] over the read model, the credentials table and the event stream.

use muninn_core::Uuid;
use muninn_core::event_store::{
    AppendError, Cause, ExpectedVersion, NonEmpty, StreamRef, StreamVersion, StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_shared::store::events::{Accompanied, SqliteEventStream};
use rusqlite::{Connection, OptionalExtension as _, Row, Transaction, params};

use super::{SqliteIdentity, UserCodec, invalid, port_error, store_error};
use crate::application::{NewUser, PasswordChange, PortError, RegisterError, Rehash, Users};
use crate::domain::{Email, Locale, PasswordHash, Registered, User, UserEvent, UserProfile};

const SELECT: &str = "SELECT user_id, email, locale, version FROM identity_users";

fn profile(row: &Row<'_>) -> rusqlite::Result<UserProfile> {
    let user_id = Uuid::parse_str(&row.get::<_, String>(0)?).map_err(|error| invalid(0, error))?;
    let email = Email::parse(&row.get::<_, String>(1)?).map_err(|error| invalid(1, error))?;
    let locale = Locale::from_tag(&row.get::<_, String>(2)?);
    let locale = locale.ok_or_else(|| invalid(2, "unknown locale"))?;
    let version = u64::try_from(row.get::<_, i64>(3)?).map_err(|error| invalid(3, error))?;
    let version = version.try_into().map_err(|error| invalid(3, error))?;
    let registered = Registered::new(email, locale);
    Ok(UserProfile::new(
        UserId::from(user_id),
        registered,
        StreamVersion::new(version),
    ))
}

fn insert_credential(
    transaction: &Transaction<'_>,
    user: UserId,
    hash: &PasswordHash,
) -> Result<(), Cause> {
    let query = "INSERT INTO identity_credentials (user_id, hash) VALUES (?1, ?2)
                 ON CONFLICT (user_id) DO UPDATE SET hash = ?2";
    transaction.execute(query, params![user.to_string(), hash.phc()])?;
    Ok(())
}

fn replace_credential(
    transaction: &Transaction<'_>,
    user: UserId,
    hash: &PasswordHash,
) -> Result<(), Cause> {
    insert_credential(transaction, user, hash)?;
    let query = "DELETE FROM identity_sessions WHERE user_id = ?1";
    transaction.execute(query, [user.to_string()])?;
    Ok(())
}

fn select_one(
    connection: &Connection,
    condition: &'static str,
    value: &str,
) -> rusqlite::Result<Option<UserProfile>> {
    let query = format!("{SELECT} WHERE {condition} = ?1");
    connection.query_row(&query, [value], profile).optional()
}

fn select_any(connection: &Connection) -> rusqlite::Result<bool> {
    let query = "SELECT EXISTS (SELECT 1 FROM identity_users)";
    connection.query_row(query, [], |row| row.get(0))
}

fn select_hash(connection: &Connection, user_id: UserId) -> rusqlite::Result<Option<PasswordHash>> {
    let query = "SELECT hash FROM identity_credentials WHERE user_id = ?1";
    let hash = |row: &Row<'_>| row.get(0).map(PasswordHash::new);
    connection
        .query_row(query, [user_id.to_string()], hash)
        .optional()
}

fn update_hash(connection: &Connection, rehash: &Rehash) -> rusqlite::Result<usize> {
    let query = "UPDATE identity_credentials SET hash = ?1 WHERE user_id = ?2 AND hash = ?3";
    let row = params![
        rehash.replacement().phc(),
        rehash.user().to_string(),
        rehash.old().phc()
    ];
    connection.execute(query, row)
}

impl SqliteIdentity {
    fn users(&self) -> SqliteEventStream<User, UserCodec> {
        self.store().events(UserCodec)
    }

    async fn find(
        &self,
        condition: &'static str,
        value: String,
    ) -> Result<Option<UserProfile>, PortError> {
        let found = self
            .store()
            .call(move |connection| select_one(connection, condition, &value));
        found.await.map_err(store_error)
    }

    /// Why an append of a new user failed: the read model refuses a taken email.
    async fn refused(&self, email: &Email, error: AppendError) -> RegisterError {
        let stale = matches!(
            error,
            AppendError::VersionConflict { .. } | AppendError::KeyDestroyed
        );
        match (stale, self.by_email(email).await) {
            (true, _) => RegisterError::IdTaken,
            (false, Ok(Some(_))) => RegisterError::EmailTaken,
            _ => port_error(error).into(),
        }
    }
}

impl Users for SqliteIdentity {
    async fn by_email(&self, email: &Email) -> Result<Option<UserProfile>, PortError> {
        self.find("email", email.as_str().to_owned()).await
    }

    async fn by_id(&self, user_id: UserId) -> Result<Option<UserProfile>, PortError> {
        self.find("user_id", user_id.to_string()).await
    }

    async fn any(&self) -> Result<bool, PortError> {
        let any = self.store().call(|connection| select_any(connection));
        any.await.map_err(store_error)
    }

    async fn register(&self, user: NewUser) -> Result<(), RegisterError> {
        let (user_id, hash) = (user.user_id(), user.hash().clone());
        let events = NonEmpty::new(UserEvent::Registered(user.registered().clone()));
        let write = StreamWrite::new(ExpectedVersion::NoStream, events, user.context());
        let credential =
            move |transaction: &Transaction<'_>| insert_credential(transaction, user_id, &hash);
        let users = self.users();
        let appended = users.append_with(
            StreamRef::new(user_id, user_id),
            Accompanied::new(write, credential),
        );
        match appended.await {
            Ok(_) => Ok(()),
            Err(error) => Err(self.refused(user.registered().email(), error).await),
        }
    }

    async fn change_password(&self, change: PasswordChange) -> Result<(), PortError> {
        let (user_id, hash) = (change.user().user_id(), change.hash().clone());
        let expected = ExpectedVersion::Exact(change.user().version());
        let events = NonEmpty::new(UserEvent::PasswordReset);
        let write = StreamWrite::new(expected, events, change.context());
        let credential =
            move |transaction: &Transaction<'_>| replace_credential(transaction, user_id, &hash);
        let users = self.users();
        let appended = users.append_with(
            StreamRef::new(user_id, user_id),
            Accompanied::new(write, credential),
        );
        appended.await.map(drop).map_err(port_error)
    }

    async fn password_of(&self, user_id: UserId) -> Result<Option<PasswordHash>, PortError> {
        let found = self
            .store()
            .call(move |connection| select_hash(connection, user_id));
        found.await.map_err(store_error)
    }

    async fn rehash(&self, rehash: Rehash) -> Result<(), PortError> {
        let done = self
            .store()
            .call(move |connection| update_hash(connection, &rehash));
        done.await.map(drop).map_err(store_error)
    }
}

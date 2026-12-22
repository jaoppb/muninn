//! `identity.users`: one row per user, which also keeps emails unique.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EventCodec as _, RecordedEvent, StoredEvent, StoredPayload};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::codec::{PASSWORD_RESET, REGISTERED, UserCodec};
use crate::domain::{Registered, UserEvent};

/// The read model of users.
#[derive(Debug, Clone, Copy, Default)]
pub struct UsersReadModel;

fn decoded(event: &StoredEvent) -> Result<UserEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the user is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    UserCodec.decode(record)
}

fn insert(
    transaction: &Transaction<'_>,
    event: &StoredEvent,
    user: &Registered,
) -> Result<(), Cause> {
    let stream = event.envelope().stream();
    let row = params![
        stream.stream_id().to_string(),
        user.email().as_str(),
        user.locale().tag(),
        i64::try_from(stream.version().get().get())?,
    ];
    let query =
        "INSERT INTO identity_users (user_id, email, locale, version) VALUES (?1, ?2, ?3, ?4)";
    transaction.execute(query, row)?;
    Ok(())
}

fn advance(transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
    let stream = event.envelope().stream();
    let row = params![
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    transaction.execute(
        "UPDATE identity_users SET version = ?1 WHERE user_id = ?2",
        row,
    )?;
    Ok(())
}

impl ReadModel for UsersReadModel {
    fn name(&self) -> &'static str {
        "identity.users"
    }

    fn revision(&self) -> u32 {
        1
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[REGISTERED, PASSWORD_RESET]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        match decoded(event)? {
            UserEvent::Registered(user) => insert(transaction, event, &user),
            UserEvent::PasswordReset => advance(transaction, event),
        }
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM identity_users", [])?;
        Ok(())
    }
}

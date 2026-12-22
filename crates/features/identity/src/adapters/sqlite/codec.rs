//! The stored JSON of the user events. One wire struct per released version, never changed.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{Email, Locale, Registered, UserEvent};

pub(super) const REGISTERED: &str = "identity.UserRegistered";
pub(super) const PASSWORD_RESET: &str = "identity.PasswordReset";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct UserRegisteredV1 {
    email: String,
    locale: String,
}

fn registered(record: &UserRegisteredV1) -> Result<UserEvent, Cause> {
    let email = Email::parse(&record.email)?;
    let locale = Locale::from_tag(&record.locale).ok_or("unknown locale")?;
    Ok(UserEvent::Registered(Registered::new(email, locale)))
}

fn record(data: &Registered) -> UserRegisteredV1 {
    UserRegisteredV1 {
        email: data.email().as_str().to_owned(),
        locale: data.locale().tag().to_owned(),
    }
}

/// A reset records nothing: its record is the empty object.
fn reset(record: &Map<String, Value>) -> Result<UserEvent, Cause> {
    record
        .is_empty()
        .then_some(UserEvent::PasswordReset)
        .ok_or_else(|| "a password reset holds no field".into())
}

/// The codec of [`UserEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct UserCodec;

impl EventCodec<UserEvent> for UserCodec {
    fn encode(&self, event: &UserEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            UserEvent::Registered(data) => (REGISTERED, serde_json::to_vec(&record(data))?),
            UserEvent::PasswordReset => (PASSWORD_RESET, serde_json::to_vec(&Map::new())?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<UserEvent, Cause> {
        match (record.event_type(), record.schema_version()) {
            (REGISTERED, 1) => registered(&serde_json::from_slice(record.json())?),
            (PASSWORD_RESET, 1) => reset(&serde_json::from_slice(record.json())?),
            _ => Err("unknown user event".into()),
        }
    }
}

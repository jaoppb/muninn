//! The JSON of requests and responses.

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use utoipa::ToSchema;

use crate::application::RegistrationStatus;
use crate::domain::{Locale, UserProfile};

/// The person's language.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub(super) enum LocaleTag {
    /// English.
    #[serde(rename = "en")]
    English,
    /// Brazilian Portuguese.
    #[serde(rename = "pt-BR")]
    PtBr,
}

impl From<LocaleTag> for Locale {
    fn from(tag: LocaleTag) -> Self {
        match tag {
            LocaleTag::English => Self::English,
            LocaleTag::PtBr => Self::PtBr,
        }
    }
}

impl From<Locale> for LocaleTag {
    fn from(locale: Locale) -> Self {
        match locale {
            Locale::English => Self::English,
            Locale::PtBr => Self::PtBr,
        }
    }
}

/// The new user's id, sign-in name and password.
#[derive(Deserialize, ToSchema)]
pub(super) struct AccountBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) user_id: String,
    /// The sign-in name.
    pub(super) email: String,
    /// 12 to 128 characters, different from the email.
    pub(super) password: String,
}

/// A new user. The JSON is flat; unknown fields are refused.
#[derive(Deserialize, ToSchema)]
#[serde(try_from = "Map<String, Value>")]
pub(super) struct RegisterBody {
    #[serde(flatten)]
    pub(super) account: AccountBody,
    /// The person's language.
    pub(super) locale: LocaleTag,
    /// Needed only while no user exists.
    #[serde(rename = "setupToken")]
    pub(super) setup_token: Option<String>,
}

/// Takes `name` out of `fields`; an absent field reads as `null`.
fn taken<T: DeserializeOwned>(
    fields: &mut Map<String, Value>,
    name: &str,
) -> Result<T, serde_json::Error> {
    serde_json::from_value(fields.remove(name).unwrap_or(Value::Null))
}

impl TryFrom<Map<String, Value>> for RegisterBody {
    type Error = serde_json::Error;

    fn try_from(mut fields: Map<String, Value>) -> Result<Self, serde_json::Error> {
        let account = AccountBody {
            user_id: taken(&mut fields, "id")?,
            email: taken(&mut fields, "email")?,
            password: taken(&mut fields, "password")?,
        };
        let body = Self {
            account,
            locale: taken(&mut fields, "locale")?,
            setup_token: taken(&mut fields, "setupToken")?,
        };
        let unknown = || serde_json::Error::custom("unknown field");
        fields.is_empty().then_some(body).ok_or_else(unknown)
    }
}

/// Who is signing in.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SignInBody {
    /// The sign-in name.
    pub(super) email: String,
    /// The password.
    pub(super) password: String,
}

/// A user.
#[derive(Serialize, ToSchema)]
pub(super) struct UserResource {
    #[serde(rename = "id")]
    user_id: String,
    email: String,
    locale: LocaleTag,
    version: u64,
}

impl From<&UserProfile> for UserResource {
    fn from(user: &UserProfile) -> Self {
        Self {
            user_id: user.user_id().to_string(),
            email: user.registered().email().as_str().to_owned(),
            locale: user.registered().locale().into(),
            version: user.version().get().get(),
        }
    }
}

/// The session of the request.
#[derive(Serialize, ToSchema)]
pub(super) struct SessionResource {
    user: UserResource,
    /// Sent back in the `X-CSRF-Token` header of every `POST`, `PUT`, `PATCH` and `DELETE`.
    #[serde(rename = "csrfToken")]
    csrf_token: String,
}

impl SessionResource {
    /// `csrf_token` is the masked text of the token, made for this answer.
    pub(super) fn new(user: &UserProfile, csrf_token: String) -> Self {
        Self {
            user: user.into(),
            csrf_token,
        }
    }
}

/// Who can register right now.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
enum RegistrationState {
    /// No user exists: the first one needs the setup token.
    Setup,
    /// Anyone can register.
    Open,
    /// Only the operator creates users.
    Closed,
}

/// What a visitor may do about signing up.
#[derive(Serialize, ToSchema)]
pub(super) struct RegistrationResource {
    status: RegistrationState,
}

impl From<RegistrationStatus> for RegistrationResource {
    fn from(status: RegistrationStatus) -> Self {
        let status = match status {
            RegistrationStatus::Setup => RegistrationState::Setup,
            RegistrationStatus::Open => RegistrationState::Open,
            RegistrationStatus::Closed => RegistrationState::Closed,
        };
        Self { status }
    }
}

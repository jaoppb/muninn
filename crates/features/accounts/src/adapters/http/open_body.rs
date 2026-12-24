//! The body of `POST /accounts`. Its schema is written by hand: the fields are grouped to be
//! read, and a derived schema would answer `allOf` where clients know one flat object.

use std::borrow::Cow;

use muninn_core::Uuid;
use muninn_core::money::Money;
use muninn_shared::http::{ColorKey, ErrorCode, Failure, IconKey, color, icon};
use serde::Deserialize;
use utoipa::openapi::schema::{AdditionalProperties, Object, ObjectBuilder, Type};
use utoipa::openapi::{Ref, RefOr, Schema};
use utoipa::{PartialSchema, ToSchema};

use super::unknown::Unknown;
use super::wire::{OpeningInput, name, opening};
use crate::domain::{AccountBank, AccountDetails, BankId};

/// What a new account is told apart by.
#[derive(Deserialize)]
struct NewAccountLabels {
    name: String,
    #[serde(rename = "bankId")]
    bank_id: String,
    icon: Option<String>,
    color: Option<String>,
}

/// A new bank account.
#[derive(Deserialize)]
pub(super) struct OpenAccountBody {
    #[serde(rename = "id")]
    pub(super) account_id: String,
    #[serde(flatten)]
    labels: NewAccountLabels,
    opening: OpeningInput,
    #[serde(flatten)]
    unknown: Unknown,
}

impl OpenAccountBody {
    /// What the account is opened with.
    pub(super) fn details(&self) -> Result<AccountDetails, Failure> {
        self.unknown.refuse()?;
        let labels = &self.labels;
        let bank_id = Uuid::parse_str(&labels.bank_id)
            .map_err(|_| ErrorCode::InvalidRequest.naming("bankId"))?;
        let bank = AccountBank::Saved(BankId::from(bank_id));
        let balance = Money::try_from(&self.opening.balance);
        let opening = opening(balance, &self.opening.date)?;
        let details = AccountDetails::new(name(&labels.name)?, bank, opening);
        let details = details.drawn(icon(labels.icon.as_deref())?);
        Ok(details.tinted(color(labels.color.as_deref())?))
    }
}

fn text(description: &str) -> Object {
    ObjectBuilder::new()
        .schema_type(Type::String)
        .description(Some(description))
        .build()
}

/// A key of the schema `name`, or `null`.
fn optional(name: Cow<'static, str>) -> Schema {
    let null = ObjectBuilder::new().schema_type(Type::Null);
    let either = utoipa::openapi::schema::OneOfBuilder::new()
        .item(null)
        .item(Ref::from_schema_name(name));
    either.into()
}

fn properties(object: ObjectBuilder) -> ObjectBuilder {
    let opening = Ref::from_schema_name(OpeningInput::name());
    object
        .property("id", text("A UUID v7 the client chose."))
        .property("name", text("1 to 100 characters."))
        .property(
            "bankId",
            text("The id of one of the person's active banks."),
        )
        .property("opening", opening)
        .property("icon", optional(IconKey::name()))
        .property("color", optional(ColorKey::name()))
}

impl PartialSchema for OpenAccountBody {
    fn schema() -> RefOr<Schema> {
        let object = properties(ObjectBuilder::new())
            .description(Some("A new bank account."))
            .required("id")
            .required("name")
            .required("bankId")
            .required("opening")
            .additional_properties(Some(AdditionalProperties::FreeForm(false)));
        object.into()
    }
}

impl ToSchema for OpenAccountBody {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("OpenAccountBody")
    }

    fn schemas(schemas: &mut Vec<(String, RefOr<Schema>)>) {
        schemas.push((OpeningInput::name().into(), OpeningInput::schema()));
        schemas.push((IconKey::name().into(), IconKey::schema()));
        schemas.push((ColorKey::name().into(), ColorKey::schema()));
        OpeningInput::schemas(schemas);
    }
}

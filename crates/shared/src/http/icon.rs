//! The icon of a record as the API carries it: a key of the catalogue of `muninn-core`.

use std::borrow::Cow;

use muninn_core::icon::Icon;
use utoipa::openapi::schema::{ObjectBuilder, Type};
use utoipa::openapi::{RefOr, Schema};
use utoipa::{PartialSchema, ToSchema};

use super::{ErrorCode, Failure};

/// The schema of an icon key, listing the whole catalogue as `Icon`.
#[derive(Debug, Clone, Copy)]
pub struct IconKey;

impl PartialSchema for IconKey {
    fn schema() -> RefOr<Schema> {
        let object = ObjectBuilder::new()
            .schema_type(Type::String)
            .description(Some("A preset icon."))
            .enum_values(Some(Icon::KEYS));
        object.into()
    }
}

impl ToSchema for IconKey {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("Icon")
    }
}

/// The icon the request field `icon` asks for.
///
/// # Errors
///
/// `unknown_icon` for a key outside the catalogue.
pub fn icon(key: Option<&str>) -> Result<Option<Icon>, Failure> {
    let parsed = key.map(Icon::parse).transpose();
    parsed.map_err(|_| ErrorCode::UnknownIcon.naming("icon"))
}

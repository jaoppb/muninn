//! The color of a record as the API carries it: a key of the palette of `muninn-core`.

use std::borrow::Cow;

use muninn_core::color::Color;
use utoipa::openapi::schema::{ObjectBuilder, Type};
use utoipa::openapi::{RefOr, Schema};
use utoipa::{PartialSchema, ToSchema};

use super::{ErrorCode, Failure};

/// The schema of a color key, listing the whole palette as `Color`.
#[derive(Debug, Clone, Copy)]
pub struct ColorKey;

impl PartialSchema for ColorKey {
    fn schema() -> RefOr<Schema> {
        let object = ObjectBuilder::new()
            .schema_type(Type::String)
            .description(Some("A preset color."))
            .enum_values(Some(Color::KEYS));
        object.into()
    }
}

impl ToSchema for ColorKey {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("Color")
    }
}

/// The color the request field `color` asks for.
///
/// # Errors
///
/// `unknown_color` for a key outside the palette.
pub fn color(key: Option<&str>) -> Result<Option<Color>, Failure> {
    let parsed = key.map(Color::parse).transpose();
    parsed.map_err(|_| ErrorCode::UnknownColor.naming("color"))
}

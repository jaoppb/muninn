//! The `icon` and `color` of an answer, flattened beside the fields of the record.

use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::look::Look;
use serde::Serialize;
use utoipa::ToSchema;

use super::{ColorKey, IconKey};

/// How a record looks.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct LookResource {
    /// `null` for the default of its kind.
    #[schema(required = true, value_type = Option<IconKey>)]
    icon: Option<&'static str>,
    /// `null` for no color.
    #[schema(required = true, value_type = Option<ColorKey>)]
    color: Option<&'static str>,
}

impl From<Look> for LookResource {
    fn from(look: Look) -> Self {
        Self {
            icon: look.icon().map(Icon::key),
            color: look.color().map(Color::key),
        }
    }
}

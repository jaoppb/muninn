//! How a record looks, always as the object `look` (ADR 0018).

use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::look::Look;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{ColorKey, Failure, IconKey, color, icon};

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

/// How a new record should look, as sent. Without a key, the default.
#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LookInput {
    #[schema(value_type = Option<IconKey>)]
    icon: Option<String>,
    #[schema(value_type = Option<ColorKey>)]
    color: Option<String>,
}

impl LookInput {
    /// The icon asked for.
    ///
    /// # Errors
    ///
    /// When it is not in the catalogue.
    pub fn icon(&self) -> Result<Option<Icon>, Failure> {
        icon(self.icon.as_deref()).map_err(|refused| refused.renamed("look.icon"))
    }

    /// The color asked for.
    ///
    /// # Errors
    ///
    /// When it is not in the palette.
    pub fn color(&self) -> Result<Option<Color>, Failure> {
        color(self.color.as_deref()).map_err(|refused| refused.renamed("look.color"))
    }
}

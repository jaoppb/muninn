//! The language of the API's bodies.

use muninn_core::locale::Locale;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// The person's language.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub enum LocaleTag {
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

//! The person's language (ADR 0007).

/// A language Muninn is complete in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    /// English.
    English,
    /// Brazilian Portuguese.
    PtBr,
}

impl Locale {
    /// The language tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::PtBr => "pt-BR",
        }
    }

    /// The locale of `tag`.
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        [Self::English, Self::PtBr]
            .into_iter()
            .find(|locale| locale.tag() == tag)
    }
}

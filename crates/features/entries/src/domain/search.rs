//! Text folded for searching: no case, accents or extra spaces.

use std::fmt;

use unicode_normalization::UnicodeNormalization as _;
use unicode_normalization::char::is_combining_mark;

/// `text` without case, accents and extra spaces.
pub(super) fn folded(text: &str) -> String {
    let spaced = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let lowercase = spaced.to_lowercase();
    lowercase
        .nfd()
        .filter(|letter| !is_combining_mark(*letter))
        .collect()
}

/// Folded text to find, or to find in. It never prints in `Debug`, because it is personal data.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchKey(String);

impl SearchKey {
    /// The folded `text`, `None` when nothing is left.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let folded = folded(text);
        (!folded.is_empty()).then_some(Self(folded))
    }

    /// The folded text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SearchKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SearchKey(redacted)")
    }
}

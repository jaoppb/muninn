//! Free text people type: folded for searching, and the note on a record.

use std::fmt;

use unicode_normalization::UnicodeNormalization as _;
use unicode_normalization::char::is_combining_mark;

/// The most characters a note has.
const LONGEST_NOTE: usize = 500;

/// `text` without case, accents and extra spaces.
#[must_use]
pub fn folded(text: &str) -> String {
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

/// Longer than 500 characters or holding a control character other than a line break.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a note")]
pub struct InvalidNote;

/// Free text on an entry: trimmed, with `\n` line breaks. It never prints in `Debug`, because it
/// is personal data.
#[derive(Clone, PartialEq, Eq)]
pub struct Note(String);

impl Note {
    /// Tidies `raw`. A blank one is no note.
    ///
    /// # Errors
    ///
    /// [`InvalidNote`].
    pub fn parse(raw: &str) -> Result<Option<Self>, InvalidNote> {
        let text = raw.replace("\r\n", "\n");
        let text = text.trim();
        let controlled = text.chars().any(|one| one.is_control() && one != '\n');
        let fits = text.chars().count() <= LONGEST_NOTE && !controlled;
        fits.then(|| (!text.is_empty()).then(|| Self(text.to_owned())))
            .ok_or(InvalidNote)
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Note {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Note(redacted)")
    }
}

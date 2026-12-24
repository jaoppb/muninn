//! The preset color of a named thing, from a closed palette (ADR 0016). It is Muninn's own key,
//! never a hex value, and the web app gives it its tints.

/// Not a key of the palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a color")]
pub struct UnknownColor;

/// One color of the palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(&'static str);

impl Color {
    /// Every key, as in `docs/design/icons.md`. A released key is never removed or renamed.
    pub const KEYS: [&'static str; 8] = [
        "red", "orange", "amber", "green", "teal", "blue", "purple", "pink",
    ];

    /// The color of `key`.
    ///
    /// # Errors
    ///
    /// [`UnknownColor`] unless `key` is one of [`Color::KEYS`].
    pub fn parse(key: &str) -> Result<Self, UnknownColor> {
        let found = Self::KEYS.into_iter().find(|known| *known == key);
        found.map(Self).ok_or(UnknownColor)
    }

    /// Its stable key.
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.0
    }
}

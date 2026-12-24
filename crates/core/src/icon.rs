//! The preset icon of a named thing, from a closed catalogue (ADR 0016). It is Muninn's own key,
//! never a URL or an uploaded file, and the web app draws it.

/// Not a key of the catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not an icon")]
pub struct UnknownIcon;

/// One icon of the catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Icon(&'static str);

impl Icon {
    /// Every key, grouped as in `docs/design/icons.md`. A released key is never removed or
    /// renamed.
    pub const KEYS: [&'static str; 87] = [
        // Money and banks.
        "bank",
        "wallet",
        "savings",
        "cash",
        "coins",
        "payer",
        "dollar",
        "card",
        "vault",
        "investment",
        "chart",
        "receipt",
        "percent",
        "crypto",
        "exchange",
        // Shops and places.
        "store",
        "supermarket",
        "shopping",
        "restaurant",
        "cafe",
        "bakery",
        "fast-food",
        "bar",
        "fuel",
        "car",
        "bus",
        "train",
        "plane",
        "home",
        "hospital",
        "pharmacy",
        "gym",
        "school",
        "hotel",
        // People and payers.
        "person",
        "people",
        "child",
        "family",
        "work",
        "company",
        "industry",
        "partner",
        "care",
        "government",
        // General.
        "tag",
        "heart",
        "star",
        "gift",
        "book",
        "games",
        "music",
        "movies",
        "tv",
        "phone",
        "internet",
        "energy",
        "water",
        "gas",
        "repairs",
        "clothing",
        "pet",
        "travel",
        "recurring",
        // Brands.
        "brand-banco-do-brasil",
        "brand-banco-pan",
        "brand-banrisul",
        "brand-bradesco",
        "brand-btg-pactual",
        "brand-c6",
        "brand-caixa",
        "brand-flash",
        "brand-icloud",
        "brand-inter",
        "brand-itau",
        "brand-mercado-pago",
        "brand-neon",
        "brand-netflix",
        "brand-nubank",
        "brand-pagbank",
        "brand-picpay",
        "brand-safra",
        "brand-santander",
        "brand-sicoob",
        "brand-sicredi",
        "brand-spotify",
        "brand-wise",
        "brand-xp",
    ];

    /// The icon of `key`.
    ///
    /// # Errors
    ///
    /// [`UnknownIcon`] unless `key` is one of [`Icon::KEYS`].
    pub fn parse(key: &str) -> Result<Self, UnknownIcon> {
        let found = Self::KEYS.into_iter().find(|known| *known == key);
        found.map(Self).ok_or(UnknownIcon)
    }

    /// Its stable key.
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.0
    }
}

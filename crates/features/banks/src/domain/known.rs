//! A bank of the catalogue, and the card products it issues.

use std::fmt;

use muninn_core::Uuid;
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;

use super::BankId;
use super::catalogue::CATALOGUE;

/// The stable key of a known bank or product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Key(&'static str);

/// A brand name, never translated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Title(&'static str);

/// The brand key of the icon catalogue, when Muninn holds the logo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Logo(Option<&'static str>);

/// The card products a bank issues.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Products(&'static [CardProduct]);

/// A card product of a known bank. Its key is kept forever.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardProduct {
    key: Key,
    title: Title,
}

impl CardProduct {
    pub(super) const fn new(key: &'static str, name: &'static str) -> Self {
        Self {
            key: Key(key),
            title: Title(name),
        }
    }

    /// Its stable key, unique within its bank.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        self.key.0
    }

    /// Its brand name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.title.0
    }
}

/// A bank Muninn knows. Each person gets a bank of their own from it.
#[derive(Clone, Copy)]
pub struct KnownBank {
    key: Key,
    title: Title,
    logo: Logo,
    products: Products,
}

impl KnownBank {
    pub(super) const fn new(key: &'static str, name: &'static str) -> Self {
        Self {
            key: Key(key),
            title: Title(name),
            logo: Logo(None),
            products: Products(&[]),
        }
    }

    /// The same bank drawn with the brand `icon`.
    pub(super) const fn drawn(mut self, icon: &'static str) -> Self {
        self.logo = Logo(Some(icon));
        self
    }

    /// The same bank issuing `products`.
    pub(super) const fn issuing(mut self, products: &'static [CardProduct]) -> Self {
        self.products = Products(products);
        self
    }

    /// Every known bank.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &CATALOGUE
    }

    /// The bank with the key `key`.
    #[must_use]
    pub fn find(key: &str) -> Option<&'static Self> {
        CATALOGUE.iter().find(|known| known.key.0 == key)
    }

    /// Its stable key.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        self.key.0
    }

    /// The name its bank starts with.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.title.0
    }

    /// The icon its bank starts with.
    #[must_use]
    pub fn icon(&self) -> Option<Icon> {
        self.logo.0.and_then(|key| Icon::parse(key).ok())
    }

    /// The card products it issues.
    #[must_use]
    pub const fn products(&self) -> &'static [CardProduct] {
        self.products.0
    }

    /// The id of the bank `owner` gets from it: derived, so making it twice makes one.
    #[must_use]
    pub fn seeded_id(&self, owner: UserId) -> BankId {
        let namespace = Uuid::from(owner);
        let name = format!("banks:{}", self.key.0);
        BankId::from(Uuid::new_v5(&namespace, name.as_bytes()))
    }
}

/// Two entries of the catalogue are the same bank when they share a key.
impl PartialEq for KnownBank {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for KnownBank {}

/// Which bank a person holds is personal data, so it is not printed.
impl fmt::Debug for KnownBank {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("KnownBank(redacted)")
    }
}

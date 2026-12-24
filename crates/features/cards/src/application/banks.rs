//! The port to the person's banks, which another slice records.

use std::future::Future;

use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::ids::{CorrelationId, UserId};
use muninn_core::look::Look;

use super::PortError;
use crate::domain::{BankId, BankState, BankTitle, ProductKey};

/// The acting person and the request they make.
#[derive(Debug, Clone, Copy)]
pub struct Asking {
    owner: UserId,
    correlation: CorrelationId,
}

impl Asking {
    /// The request `correlation` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, correlation: CorrelationId) -> Self {
        Self { owner, correlation }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The request.
    #[must_use]
    pub const fn correlation(&self) -> CorrelationId {
        self.correlation
    }
}

/// A card product a bank offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedProduct {
    key: ProductKey,
    title: BankTitle,
}

impl LinkedProduct {
    /// The product `key` called `title`.
    #[must_use]
    pub const fn new(key: ProductKey, title: BankTitle) -> Self {
        Self { key, title }
    }

    /// Its key.
    #[must_use]
    pub const fn key(&self) -> &ProductKey {
        &self.key
    }

    /// Its brand name.
    #[must_use]
    pub const fn title(&self) -> &BankTitle {
        &self.title
    }
}

/// What a bank is shown by.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Mark {
    title: BankTitle,
    look: Look,
}

/// The products a bank offers.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Products(Vec<LinkedProduct>);

/// A bank of the person, as a card shows it and is checked against it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedBank {
    bank_id: BankId,
    mark: Mark,
    state: BankState,
    products: Products,
}

impl LinkedBank {
    /// The active bank `bank_id` called `title`, with no icon and no products.
    #[must_use]
    pub const fn new(bank_id: BankId, title: BankTitle) -> Self {
        Self {
            bank_id,
            mark: Mark {
                title,
                look: Look::EMPTY,
            },
            state: BankState::Active,
            products: Products(Vec::new()),
        }
    }

    /// The same bank drawn as `icon`.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.mark.look = self.mark.look.drawn(icon);
        self
    }

    /// The same bank in `color`.
    #[must_use]
    pub const fn tinted(mut self, color: Option<Color>) -> Self {
        self.mark.look = self.mark.look.tinted(color);
        self
    }

    /// The same bank in `state`.
    #[must_use]
    pub fn standing(self, state: BankState) -> Self {
        Self { state, ..self }
    }

    /// The same bank offering `products`.
    #[must_use]
    pub fn offering(self, products: Vec<LinkedProduct>) -> Self {
        Self {
            products: Products(products),
            ..self
        }
    }

    /// Its id.
    #[must_use]
    pub const fn bank_id(&self) -> BankId {
        self.bank_id
    }

    /// Its name.
    #[must_use]
    pub const fn title(&self) -> &BankTitle {
        &self.mark.title
    }

    /// Its icon.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.mark.look.icon()
    }

    /// Its icon and color.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.mark.look
    }

    /// Whether it takes new cards.
    #[must_use]
    pub const fn state(&self) -> BankState {
        self.state
    }

    /// The product it offers under `key`.
    #[must_use]
    pub fn product(&self, key: &ProductKey) -> Option<&LinkedProduct> {
        self.products.0.iter().find(|product| product.key() == key)
    }
}

/// The banks of every person.
pub trait CardBanks: Send + Sync + 'static {
    /// The bank `bank_id` of the person asking. Another person's is not found.
    fn find(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<LinkedBank>, PortError>> + Send;
}

//! Who is on the other side of a recurrence and how the money moves.

use super::{AccountId, CardId, PlaceId, SourceId, TagId};

/// Which way the money goes. It is fixed when a recurrence is declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// An expense.
    Expense,
    /// An income.
    Income,
}

/// How an account pays or receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// By Pix.
    Pix,
    /// By boleto.
    Boleto,
    /// By debit card.
    Debit,
    /// In cash.
    Cash,
    /// By TED.
    Ted,
    /// Through the payroll of an employer.
    Payroll,
}

impl Method {
    /// Whether money going `flow` can move this way: a payroll does not pay for anyone, and a
    /// debit card does not receive.
    #[must_use]
    pub const fn fits(self, flow: Flow) -> bool {
        match flow {
            Flow::Expense => !matches!(self, Self::Payroll),
            Flow::Income => !matches!(self, Self::Debit),
        }
    }
}

/// A method money going that way does not take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("money going that way does not move like that")]
pub struct MethodNotAccepted;

/// What pays an expense.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spending {
    /// A bank account.
    Account {
        /// Which one.
        account: AccountId,
        /// How it pays.
        method: Method,
    },
    /// A credit card, always in one installment.
    Card(CardId),
}

/// Who is on the other side and what the money moves through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payment {
    /// An expense.
    Spent {
        /// Where.
        place: PlaceId,
        /// What pays it.
        spending: Spending,
    },
    /// An income.
    Received {
        /// Who pays it.
        source: SourceId,
        /// The account that receives it.
        into: AccountId,
        /// How, when said.
        method: Option<Method>,
    },
}

/// A record of another slice a recurrence refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reference {
    /// A bank account.
    Account(AccountId),
    /// A credit card.
    Card(CardId),
    /// A place.
    Place(PlaceId),
    /// A source.
    Source(SourceId),
    /// A tag.
    Tag(TagId),
}

impl Payment {
    /// Which way the money goes.
    #[must_use]
    pub const fn flow(&self) -> Flow {
        match self {
            Self::Spent { .. } => Flow::Expense,
            Self::Received { .. } => Flow::Income,
        }
    }

    /// The account or card the money moves through.
    #[must_use]
    pub const fn through(&self) -> Reference {
        match *self {
            Self::Spent { spending, .. } => match spending {
                Spending::Account { account, .. } => Reference::Account(account),
                Spending::Card(card) => Reference::Card(card),
            },
            Self::Received { into, .. } => Reference::Account(into),
        }
    }

    /// The place or the source.
    #[must_use]
    pub const fn counterparty(&self) -> Reference {
        match *self {
            Self::Spent { place, .. } => Reference::Place(place),
            Self::Received { source, .. } => Reference::Source(source),
        }
    }

    /// Whether the method fits the way the money goes.
    ///
    /// # Errors
    ///
    /// [`MethodNotAccepted`].
    pub fn accepted(self) -> Result<Self, MethodNotAccepted> {
        let method = match self {
            Self::Spent {
                spending: Spending::Account { method, .. },
                ..
            } => Some(method),
            Self::Spent { .. } => None,
            Self::Received { method, .. } => method,
        };
        let fits = method.is_none_or(|method| method.fits(self.flow()));
        fits.then_some(self).ok_or(MethodNotAccepted)
    }
}

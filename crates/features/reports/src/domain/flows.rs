//! What a month bought and moved, entry by entry, and the names it goes by.

use super::{CardId, CardStatements, Moved, Share, Tag, TagId};

/// How money was spent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Method {
    /// Pix.
    Pix,
    /// A boleto.
    Boleto,
    /// A debit card.
    Debit,
    /// Notes and coins.
    Cash,
    /// A TED.
    Ted,
    /// A credit card, or a payment of its statement.
    CreditCard,
    /// An expense recorded before methods, which names none.
    Unstated,
}

/// An expense of a bank account dated in the month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expense {
    method: Method,
    share: Share,
}

impl Expense {
    /// `share`, paid by `method`.
    #[must_use]
    pub const fn new(method: Method, share: Share) -> Self {
        Self { method, share }
    }

    /// How it was paid.
    #[must_use]
    pub const fn method(&self) -> Method {
        self.method
    }

    /// What it was.
    #[must_use]
    pub const fn share(&self) -> &Share {
        &self.share
    }
}

/// A purchase on a card dated in the month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Charge {
    card: CardId,
    share: Share,
}

impl Charge {
    /// `share` on `card`.
    #[must_use]
    pub const fn new(card: CardId, share: Share) -> Self {
        Self { card, share }
    }

    /// The card.
    #[must_use]
    pub const fn card(&self) -> CardId {
        self.card
    }

    /// What it was.
    #[must_use]
    pub const fn share(&self) -> &Share {
        &self.share
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Expenses(Vec<Expense>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Charges(Vec<Charge>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Transfers(Vec<Moved>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Cards(Vec<CardStatements>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Tags(Vec<Tag>);

/// The month's account expenses, card purchases and transfers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entries {
    expenses: Expenses,
    charges: Charges,
    transfers: Transfers,
}

impl Entries {
    /// These three.
    #[must_use]
    pub const fn new(expenses: Vec<Expense>, charges: Vec<Charge>, transfers: Vec<Moved>) -> Self {
        Self {
            expenses: Expenses(expenses),
            charges: Charges(charges),
            transfers: Transfers(transfers),
        }
    }

    /// The expenses of accounts.
    #[must_use]
    pub fn expenses(&self) -> &[Expense] {
        &self.expenses.0
    }

    /// The purchases on cards.
    #[must_use]
    pub fn charges(&self) -> &[Charge] {
        &self.charges.0
    }

    /// The transfers.
    #[must_use]
    pub fn transfers(&self) -> &[Moved] {
        &self.transfers.0
    }
}

/// Everything about a month that is not already a total.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details {
    entries: Entries,
    cards: Cards,
    tags: Tags,
    interest: Option<TagId>,
}

impl Details {
    /// The month's entries and every card.
    #[must_use]
    pub fn new(entries: Entries, cards: Vec<CardStatements>) -> Self {
        Self {
            entries,
            cards: Cards(cards),
            ..Self::default()
        }
    }

    /// The same with every tag, and the one interest counts in.
    #[must_use]
    pub fn naming(mut self, tags: Vec<Tag>, interest: Option<TagId>) -> Self {
        self.tags = Tags(tags);
        self.interest = interest;
        self
    }

    /// The month's entries.
    #[must_use]
    pub const fn entries(&self) -> &Entries {
        &self.entries
    }

    /// Every card.
    #[must_use]
    pub fn cards(&self) -> &[CardStatements] {
        &self.cards.0
    }

    /// Every tag, whether the month has entries with it or not.
    #[must_use]
    pub fn tags(&self) -> &[Tag] {
        &self.tags.0
    }

    /// The tag carried interest counts in, none before it was chosen.
    #[must_use]
    pub const fn interest(&self) -> Option<TagId> {
        self.interest
    }
}

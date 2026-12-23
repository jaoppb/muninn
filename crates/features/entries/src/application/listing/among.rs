//! The accounts, tags and payment methods a list keeps to.

use std::collections::BTreeSet;

use crate::domain::{AccountId, CardId, MethodKind, PaidFrom, PaymentMethod, TagId, TagSet};

/// An account or a card to keep to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    Account(AccountId),
    Card(CardId),
}

impl From<PaidFrom> for Source {
    fn from(paid: PaidFrom) -> Self {
        match paid {
            PaidFrom::Account(account) => Self::Account(account),
            PaidFrom::CreditCard(card) => Self::Card(card),
        }
    }
}

/// Some values, none meaning no restriction.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Named<I>(BTreeSet<I>);

impl<I> Default for Named<I> {
    fn default() -> Self {
        Self(BTreeSet::new())
    }
}

/// The accounts and cards, tags and payment methods to keep to.
///
/// An entry matches any one of each; none named means all. Accounts and cards are one filter:
/// what an entry was paid from. A method of `None` stands for the entries that record none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Among {
    sources: Named<Source>,
    tags: Named<TagId>,
    methods: Named<Option<MethodKind>>,
}

impl Among {
    /// Keeping to `accounts` and `tags`.
    #[must_use]
    pub fn new(
        accounts: impl IntoIterator<Item = AccountId>,
        tags: impl IntoIterator<Item = TagId>,
    ) -> Self {
        Self {
            sources: Named(accounts.into_iter().map(Source::Account).collect()),
            tags: Named(tags.into_iter().collect()),
            methods: Named::default(),
        }
    }

    /// The same, keeping also to what was paid with one of `cards`.
    #[must_use]
    pub fn charged_to(mut self, cards: impl IntoIterator<Item = CardId>) -> Self {
        self.sources.0.extend(cards.into_iter().map(Source::Card));
        self
    }

    /// The same, keeping also to `methods`.
    #[must_use]
    pub fn paying_with(mut self, methods: impl IntoIterator<Item = Option<MethodKind>>) -> Self {
        self.methods = Named(methods.into_iter().collect());
        self
    }

    /// The methods named.
    pub fn methods(&self) -> impl Iterator<Item = Option<MethodKind>> + '_ {
        self.methods.0.iter().copied()
    }

    /// Whether an entry paid by `method` matches.
    #[must_use]
    pub fn admits_method(&self, method: Option<PaymentMethod>) -> bool {
        let named = &self.methods.0;
        named.is_empty() || named.contains(&method.map(PaymentMethod::kind))
    }

    /// The accounts named.
    pub fn accounts(&self) -> impl Iterator<Item = AccountId> + '_ {
        self.sources.0.iter().filter_map(|source| match source {
            Source::Account(account) => Some(*account),
            Source::Card(_) => None,
        })
    }

    /// The cards named.
    pub fn cards(&self) -> impl Iterator<Item = CardId> + '_ {
        self.sources.0.iter().filter_map(|source| match source {
            Source::Card(card) => Some(*card),
            Source::Account(_) => None,
        })
    }

    /// The tags named.
    pub fn tags(&self) -> impl Iterator<Item = TagId> + '_ {
        self.tags.0.iter().copied()
    }

    /// Whether an entry paid from `source` with `tags` matches.
    #[must_use]
    pub fn admits(&self, source: PaidFrom, tags: &TagSet) -> bool {
        let sources = &self.sources.0;
        let paid = sources.is_empty() || sources.contains(&source.into());
        let tagged = self.tags.0.is_empty() || self.tags().any(|tag| tags.contains(tag));
        paid && tagged
    }

    /// The same, on `account` alone.
    #[must_use]
    pub fn restricted_to(mut self, account: AccountId) -> Self {
        self.sources = Named(BTreeSet::from([Source::Account(account)]));
        self
    }
}

//! The accounts, tags and payment methods a list keeps to.

use std::collections::BTreeSet;

use crate::domain::{AccountId, MethodKind, PaymentMethod, TagId, TagSet};

/// Some values, none meaning no restriction.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Named<I>(BTreeSet<I>);

impl<I> Default for Named<I> {
    fn default() -> Self {
        Self(BTreeSet::new())
    }
}

/// The accounts, tags and payment methods to keep to. An entry matches any one of each; none named
/// means all. A method of `None` stands for the entries that record none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Among {
    accounts: Named<AccountId>,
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
            accounts: Named(accounts.into_iter().collect()),
            tags: Named(tags.into_iter().collect()),
            methods: Named::default(),
        }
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
        self.accounts.0.iter().copied()
    }

    /// The tags named.
    pub fn tags(&self) -> impl Iterator<Item = TagId> + '_ {
        self.tags.0.iter().copied()
    }

    /// Whether an entry on `account` with `tags` matches.
    #[must_use]
    pub fn admits(&self, account: AccountId, tags: &TagSet) -> bool {
        let accounts = &self.accounts.0;
        let on_account = accounts.is_empty() || accounts.contains(&account);
        let tagged = self.tags.0.is_empty() || self.tags().any(|tag| tags.contains(tag));
        on_account && tagged
    }

    /// The same, on `account` alone.
    #[must_use]
    pub fn restricted_to(mut self, account: AccountId) -> Self {
        self.accounts = Named(BTreeSet::from([account]));
        self
    }
}

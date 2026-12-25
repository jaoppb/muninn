//! The JSON of a page of entries of both kinds.

use muninn_shared::http::Failure;
use serde::Serialize;
use utoipa::ToSchema;

use super::{CardFacts, ExpenseResource, IncomeResource};
use crate::adapters::http::entry::cursor;
use crate::application::{EntryPage, ListedEntry};

/// An expense or an income, as `type` says.
#[derive(Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub(in crate::adapters::http::entry) enum EntryResource {
    /// An expense.
    Expense(ExpenseResource),
    /// An income.
    Income(IncomeResource),
}

impl EntryResource {
    /// `listed`, with its `card` facts when a card paid it.
    pub(in crate::adapters::http::entry) fn new(
        listed: &ListedEntry,
        card: CardFacts,
    ) -> Result<Self, Failure> {
        Ok(match listed {
            ListedEntry::Expense(found) => Self::Expense(ExpenseResource::new(found, card)?),
            ListedEntry::Income(found) => Self::Income(found.into()),
        })
    }
}

/// A page of entries, newest date first.
#[derive(Serialize, ToSchema)]
pub(in crate::adapters::http::entry) struct EntryList {
    items: Vec<EntryResource>,
    /// The `cursor` of the next page, `null` on the last one.
    #[schema(required = true)]
    next: Option<String>,
}

impl EntryList {
    /// The `items` of `page`.
    pub(in crate::adapters::http::entry) fn new(
        items: Vec<EntryResource>,
        page: &EntryPage,
    ) -> Self {
        Self {
            items,
            next: page.next().map(cursor::write),
        }
    }
}

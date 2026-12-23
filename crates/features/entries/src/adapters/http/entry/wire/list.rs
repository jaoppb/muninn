//! The JSON of a page of entries of both kinds.

use serde::Serialize;
use utoipa::ToSchema;

use super::{ExpenseResource, IncomeResource};
use crate::adapters::http::entry::cursor;
use crate::application::{EntryPage, ListedEntry};

/// An expense or an income, as `kind` says.
#[derive(Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub(in crate::adapters::http::entry) enum EntryResource {
    /// An expense.
    Expense(ExpenseResource),
    /// An income.
    Income(IncomeResource),
}

impl From<&ListedEntry> for EntryResource {
    fn from(listed: &ListedEntry) -> Self {
        match listed {
            ListedEntry::Expense(found) => Self::Expense(found.into()),
            ListedEntry::Income(found) => Self::Income(found.into()),
        }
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

impl From<&EntryPage> for EntryList {
    fn from(page: &EntryPage) -> Self {
        Self {
            items: page.items().iter().map(EntryResource::from).collect(),
            next: page.next().map(cursor::write),
        }
    }
}

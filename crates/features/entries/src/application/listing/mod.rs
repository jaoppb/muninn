//! Listing the entries of both kinds together, filtered, a page at a time.

mod book;
mod criteria;
mod page;

pub use book::{EntryList, EntryListing};
pub use criteria::{Among, Criteria, ListedKind, ListedState, Period, Selection};
pub use page::{EntryPage, EntryPosition, EntryQuery, Listable, ListedEntry};

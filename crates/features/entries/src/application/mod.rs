//! The use cases of the named items and of entries, and the ports they need.

mod book;
mod entry;
mod error;
mod interest;
mod listing;
mod looks;
mod page;
mod ports;
mod refund;

pub use book::{Edit, ItemBook, ItemEdit, ItemRequest, Request, TagBook};
pub use entry::{
    AccountFlows, AccountStanding, AccountStandings, CardCharge, CardCharges, CardPurchase,
    CardQuery, CardStanding, CardStandings, CardStatement, EntryBook, EntryChange, EntryEdit,
    EntryRefusal, EntryRepository, EntryRequest, FlowQuery, Reference, ReferenceRefusal,
    References, Tied, Ties, Together, Untied,
};
pub use error::{Busy, ItemRefusal, PortError, WriteError};
pub use interest::{
    InterestAsking, InterestBook, InterestChange, InterestChoices, InterestRefusal,
};
pub use listing::{
    Among, Criteria, EntryList, EntryListing, EntryPage, EntryPosition, EntryQuery, Listable,
    ListedEntry, ListedKind, ListedState, PageRefunds, Period, Purchases, Selection,
};
pub use page::{Filter, Page, PageQuery, PageSize};
pub use ports::{ItemChange, ItemRepository, Tags};
pub use refund::{
    Amendment, RefundBook, RefundCalendar, RefundChange, RefundDraft, RefundKey, RefundProfile,
    RefundRefusal, RefundRepository, RefundRequest, RefundStream, RefundValues, Today, VoidTimes,
};

/// Why a tag use case refused.
pub type TagRefusal = ItemRefusal;

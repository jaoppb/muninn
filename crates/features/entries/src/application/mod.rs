//! The use cases of the named items and the ports they need.

mod book;
mod error;
mod page;
mod ports;

pub use book::{Edit, ItemBook, ItemEdit, ItemRequest, Request, TagBook};
pub use error::{Busy, ItemRefusal, PortError, WriteError};
pub use page::{Filter, Page, PageQuery, PageSize};
pub use ports::{ItemChange, ItemRepository, Tags};

/// Why a tag use case refused.
pub type TagRefusal = ItemRefusal;

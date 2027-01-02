//! The use cases and the port they need. No IO.

mod book;
mod error;
mod ports;

pub use book::{Choosing, PreferenceBook};
pub use error::{Busy, PortError, PreferenceRefusal, WriteError};
pub use ports::{ChoiceWrite, Preferences};

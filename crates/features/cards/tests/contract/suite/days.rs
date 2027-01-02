//! The day each person is at.

use std::future::{Future, ready};

use muninn_cards::application::{PortError, Today};
use muninn_core::calendar::{CalendarDate, Clock as _};
use muninn_core::ids::UserId;
use muninn_shared::clock::ManualClock;

/// Everyone's day is the UTC day of the clock.
#[derive(Debug, Clone)]
pub(super) struct Days(pub(super) ManualClock);

impl Today for Days {
    fn today(
        &self,
        _owner: UserId,
    ) -> impl Future<Output = Result<CalendarDate, PortError>> + Send {
        ready(Ok(self.0.now().utc_date()))
    }
}

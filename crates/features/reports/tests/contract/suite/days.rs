//! The day each person is at.

use std::future::Future;

use muninn_core::calendar::{CalendarDate, Clock as _};
use muninn_core::ids::UserId;
use muninn_reports::application::{PortError, Today};
use muninn_shared::clock::ManualClock;

/// Everyone's today, as the day in UTC of a clock.
pub(super) struct Days(pub(super) ManualClock);

impl Today for Days {
    fn today(
        &self,
        _owner: UserId,
    ) -> impl Future<Output = Result<CalendarDate, PortError>> + Send {
        std::future::ready(Ok(self.0.now().utc_date()))
    }
}

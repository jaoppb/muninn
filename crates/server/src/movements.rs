//! The movements of bank accounts, across slices. No slice records any yet: #15 and #16 answer
//! this from their expenses and incomes.

use std::future::{Future, ready};

use muninn_accounts::application::{MovementWindow, Movements, PortError};
use muninn_core::money::Money;

/// Nothing has moved.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoMovements;

impl Movements for NoMovements {
    fn net(&self, window: MovementWindow) -> impl Future<Output = Result<Money, PortError>> + Send {
        ready(Ok(Money::new(0, window.currency())))
    }
}

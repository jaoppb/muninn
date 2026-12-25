//! Where a statement stands, as answered.

use serde::Serialize;
use utoipa::ToSchema;

use crate::domain::StatementStatus;

/// Where a statement stands.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum Status {
    /// Not closed yet.
    Open,
    /// Closed, with nothing paid.
    Closed,
    /// Closed, with something paid and something outstanding.
    PartlyPaid,
    /// Closed, with nothing outstanding.
    Paid,
}

impl From<StatementStatus> for Status {
    fn from(status: StatementStatus) -> Self {
        match status {
            StatementStatus::Open => Self::Open,
            StatementStatus::Closed => Self::Closed,
            StatementStatus::PartlyPaid => Self::PartlyPaid,
            StatementStatus::Paid => Self::Paid,
        }
    }
}

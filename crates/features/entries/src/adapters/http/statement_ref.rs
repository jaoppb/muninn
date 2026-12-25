//! The statement a purchase or a refund is on.

use serde::Serialize;
use utoipa::ToSchema;

use crate::application::CardStatement;

/// A statement of a card, by what identifies it and what it is called.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StatementRef {
    /// The closing date, which identifies it.
    closing_date: String,
    /// `YYYY-MM`, the month it is called by.
    month: String,
}

impl From<CardStatement> for StatementRef {
    fn from(statement: CardStatement) -> Self {
        Self {
            closing_date: statement.closing().to_string(),
            month: statement.month().to_string(),
        }
    }
}

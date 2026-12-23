//! Which accounts a request names: an id, or a page of them.

use muninn_core::Uuid;
use muninn_shared::http::{ErrorCode, Failure};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::application::{PageQuery, PageSize};
use crate::domain::BankAccountId;

/// Which page of accounts.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct ListAccounts {
    /// How many, from 1 to 100. 50 when absent.
    limit: Option<u32>,
    /// The `next` of the page before.
    cursor: Option<String>,
}

/// The id in `text`, which must be a UUID v7.
pub(super) fn account_id(text: &str) -> Option<BankAccountId> {
    let parsed = Uuid::parse_str(text).ok();
    parsed
        .filter(|uuid| uuid.get_version_num() == 7)
        .map(BankAccountId::from)
}

impl ListAccounts {
    /// What the use case is asked for.
    pub(super) fn query(&self) -> Result<PageQuery, Failure> {
        let size = self
            .limit
            .map_or_else(|| Some(PageSize::default()), PageSize::new);
        let size = size.ok_or_else(|| ErrorCode::InvalidRequest.naming("limit"))?;
        let unreadable = || ErrorCode::InvalidRequest.naming("cursor");
        let cursor = self.cursor.as_deref();
        let cursor = cursor.map(|text| account_id(text).ok_or_else(unreadable));
        Ok(PageQuery::new(size).after(cursor.transpose()?))
    }
}

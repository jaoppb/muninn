//! The JSON and the query of requests and responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::Uuid;
use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, MoneyAmount, MoneyInput, etag};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::application::{AccountBalance, Page, PageQuery, PageSize};
use crate::domain::{
    AccountDetails, AccountName, AccountState, BankAccountId, Institution, Opening,
};

/// A new bank account.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct OpenAccountBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) account_id: String,
    /// 1 to 100 characters.
    name: String,
    /// The bank or wallet, 1 to 100 characters.
    institution: String,
    /// What the account held, and since when.
    opening: OpeningInput,
}

/// The opening of a new account.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct OpeningInput {
    /// What it held on that date.
    balance: MoneyInput,
    /// `YYYY-MM-DD`. Entries from this day on change the balance.
    date: String,
}

/// An opening balance and its date.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct OpeningBalance {
    /// In the account's currency.
    balance: MoneyAmount,
    /// `YYYY-MM-DD`.
    date: String,
}

/// Another name for an account.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RenameAccountBody {
    /// 1 to 100 characters.
    pub(super) name: String,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The opening balance and date the account should have had.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CorrectOpeningBody {
    /// The opening it should have had.
    opening: OpeningBalance,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The version an action on an account saw.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AccountVersionBody {
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// Serializes the state as the boolean `archived`.
mod archived_flag {
    use serde::Serializer;

    use crate::domain::AccountState;

    pub(super) fn serialize<S: Serializer>(
        state: impl std::borrow::Borrow<AccountState>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*state.borrow() == AccountState::Archived)
    }
}

/// Which account it is.
#[derive(Serialize, ToSchema)]
pub(super) struct AccountLabels {
    #[serde(rename = "id")]
    account_id: String,
    name: String,
    institution: String,
}

/// Where the account stands.
#[derive(Serialize, ToSchema)]
pub(super) struct AccountStanding {
    /// An archived account keeps its history and takes no new entries.
    #[serde(rename = "archived", serialize_with = "archived_flag::serialize")]
    #[schema(value_type = bool)]
    state: AccountState,
    version: u64,
}

/// A bank account.
#[derive(Serialize, ToSchema)]
pub(super) struct AccountResource {
    #[serde(flatten)]
    labels: AccountLabels,
    opening: OpeningBalance,
    /// The opening balance and every entry from the opening date on.
    balance: MoneyAmount,
    #[serde(flatten)]
    standing: AccountStanding,
}

impl From<&AccountBalance> for AccountResource {
    fn from(found: &AccountBalance) -> Self {
        let profile = found.profile();
        let details = profile.account().details();
        Self {
            labels: AccountLabels {
                account_id: profile.key().account_id().to_string(),
                name: details.name().as_str().to_owned(),
                institution: details.institution().as_str().to_owned(),
            },
            opening: OpeningBalance {
                balance: details.opening().balance().into(),
                date: details.opening().date().to_string(),
            },
            balance: found.balance().into(),
            standing: AccountStanding {
                state: profile.account().state(),
                version: profile.version().get().get(),
            },
        }
    }
}

/// A page of accounts, newest first.
#[derive(Serialize, ToSchema)]
pub(super) struct AccountList {
    items: Vec<AccountResource>,
    /// The `cursor` of the next page, `null` on the last one.
    #[schema(required = true)]
    next: Option<String>,
}

impl From<&Page<AccountBalance>> for AccountList {
    fn from(page: &Page<AccountBalance>) -> Self {
        Self {
            items: page.items().iter().map(AccountResource::from).collect(),
            next: page.next().map(|account_id| account_id.to_string()),
        }
    }
}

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

/// The account name in `text`.
pub(super) fn name(text: &str) -> Result<AccountName, Failure> {
    AccountName::parse(text).map_err(|_| ErrorCode::InvalidName.naming("name"))
}

/// The opening of `balance`, read from the request, on the day in `date`.
fn opening<E>(balance: Result<Money, E>, date: &str) -> Result<Opening, Failure> {
    let balance = balance.map_err(|_| ErrorCode::UnknownCurrency.naming("opening.balance"))?;
    let date = date.parse();
    let date = date.map_err(|_| ErrorCode::InvalidRequest.naming("opening.date"))?;
    Ok(Opening::new(balance, date))
}

impl OpenAccountBody {
    /// What the account is opened with.
    pub(super) fn details(&self) -> Result<AccountDetails, Failure> {
        let institution = Institution::parse(&self.institution)
            .map_err(|_| ErrorCode::InvalidName.naming("institution"))?;
        let balance = Money::try_from(&self.opening.balance);
        let opening = opening(balance, &self.opening.date)?;
        Ok(AccountDetails::new(name(&self.name)?, institution, opening))
    }
}

impl CorrectOpeningBody {
    /// The new opening.
    pub(super) fn opening(&self) -> Result<Opening, Failure> {
        let balance = Money::try_from(&self.opening.balance);
        opening(balance, &self.opening.date)
    }
}

/// An account as the answer to a request for it, with its `ETag`.
pub(super) fn answer(found: &AccountBalance) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(found.profile().version()))]);
    (headers, Json(AccountResource::from(found)))
}

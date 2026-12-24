//! The JSON and the query of requests and responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::money::Money;
use muninn_shared::http::{
    ColorKey, ErrorCode, Failure, IconKey, LookResource, MoneyAmount, MoneyInput, etag,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::application::{AccountBalance, LinkedBank, Page};
use crate::domain::{AccountName, AccountState, BankState, Opening};

/// The opening of a new account.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct OpeningInput {
    /// What it held on that date.
    pub(super) balance: MoneyInput,
    /// `YYYY-MM-DD`. Entries from this day on change the balance.
    pub(super) date: String,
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

/// The icon to draw an account with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeAccountIconBody {
    /// The icon, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<IconKey>)]
    pub(super) icon: Option<String>,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The color to tint an account with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeAccountColorBody {
    /// The color, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<ColorKey>)]
    pub(super) color: Option<String>,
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

/// Serializes the state of a bank as the boolean `archived`.
mod archived_bank {
    use serde::Serializer;

    use crate::domain::BankState;

    pub(super) fn serialize<S: Serializer>(
        state: impl std::borrow::Borrow<BankState>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*state.borrow() == BankState::Archived)
    }
}

/// The bank an account is held at.
#[derive(Serialize, ToSchema)]
pub(super) struct AccountBankResource {
    #[serde(rename = "id")]
    bank_id: String,
    name: String,
    /// The icon is what an account with none of its own is drawn as.
    #[serde(flatten)]
    look: LookResource,
    /// An archived bank takes no new account.
    #[serde(rename = "archived", serialize_with = "archived_bank::serialize")]
    #[schema(value_type = bool)]
    state: BankState,
}

impl From<&LinkedBank> for AccountBankResource {
    fn from(bank: &LinkedBank) -> Self {
        Self {
            bank_id: bank.bank_id().to_string(),
            name: bank.title().as_str().to_owned(),
            look: bank.look().into(),
            state: bank.state(),
        }
    }
}

/// Which account it is.
#[derive(Serialize, ToSchema)]
pub(super) struct AccountLabels {
    #[serde(rename = "id")]
    account_id: String,
    name: String,
    bank: AccountBankResource,
    #[serde(flatten)]
    look: LookResource,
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
                bank: found.bank().into(),
                look: details.look().into(),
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

/// The account name in `text`.
pub(super) fn name(text: &str) -> Result<AccountName, Failure> {
    AccountName::parse(text).map_err(|_| ErrorCode::InvalidName.naming("name"))
}

/// The opening of `balance`, read from the request, on the day in `date`.
pub(super) fn opening<E>(balance: Result<Money, E>, date: &str) -> Result<Opening, Failure> {
    let balance = balance.map_err(|_| ErrorCode::UnknownCurrency.naming("opening.balance"))?;
    let date = date.parse();
    let date = date.map_err(|_| ErrorCode::InvalidRequest.naming("opening.date"))?;
    Ok(Opening::new(balance, date))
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

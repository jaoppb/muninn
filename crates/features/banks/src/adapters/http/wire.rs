//! The JSON and the query of requests.

use axum::Json;
use axum::extract::rejection::JsonRejection;
use muninn_core::Uuid;
use muninn_core::text::SearchKey;
use muninn_shared::http::{ColorKey, ErrorCode, Failure, IconKey, LookInput};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::application::{Filter, PageQuery, PageSize};
use crate::domain::{BankId, BankLabel, BankName, BankState};

/// A new bank of the person's own.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CreateBankBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    bank_id: String,
    /// 1 to 50 characters, unique ignoring case, accents and extra spaces.
    name: String,
    /// What to draw the bank with.
    look: Option<LookInput>,
}

/// A bank to create, read from its body.
pub(super) struct NewBank {
    bank_id: BankId,
    label: BankLabel,
}

impl NewBank {
    pub(super) const fn bank_id(&self) -> BankId {
        self.bank_id
    }

    pub(super) fn into_label(self) -> BankLabel {
        self.label
    }
}

impl CreateBankBody {
    /// The bank it asks for.
    pub(super) fn bank(&self) -> Result<NewBank, Failure> {
        let parsed =
            bank_id(&self.bank_id).filter(|found| Uuid::from(*found).get_version_num() == 7);
        let bank_id = parsed.ok_or_else(|| ErrorCode::InvalidRequest.naming("id"))?;
        let asked = self.look.as_ref();
        let drawn = asked.map(LookInput::icon).transpose()?.flatten();
        let label = BankLabel::new(name(&self.name)?, drawn);
        let tinted = asked.map(LookInput::color).transpose()?.flatten();
        let label = label.tinted(tinted);
        Ok(NewBank { bank_id, label })
    }
}

/// Another name for a bank.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RenameBankBody {
    /// 1 to 50 characters, unique ignoring case, accents and extra spaces.
    pub(super) name: String,
}

/// The icon to draw a bank with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeBankIconBody {
    /// The icon, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<IconKey>)]
    pub(super) icon: Option<String>,
}

/// The color to tint a bank with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeBankColorBody {
    /// The color, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<ColorKey>)]
    pub(super) color: Option<String>,
}

/// Which banks to list.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct ListBanks {
    /// Part of the name, ignoring case, accents and extra spaces.
    search: Option<String>,
    /// `true` for the archived banks only, `false` for the active ones only, absent for all.
    archived: Option<bool>,
    /// How many, from 1 to 100. 50 when absent.
    limit: Option<u32>,
    /// The `next` of the page before.
    cursor: Option<String>,
}

const fn filter(archived: Option<bool>) -> Filter {
    match archived {
        None => Filter::All,
        Some(true) => Filter::Only(BankState::Archived),
        Some(false) => Filter::Only(BankState::Active),
    }
}

impl ListBanks {
    /// What the use case is asked for.
    pub(super) fn query(&self) -> Result<PageQuery, Failure> {
        let size = self
            .limit
            .map_or_else(|| Some(PageSize::default()), PageSize::new);
        let size = size.ok_or_else(|| ErrorCode::InvalidRequest.naming("limit"))?;
        let unreadable = || ErrorCode::InvalidRequest.naming("cursor");
        let cursor = self.cursor.as_deref();
        let cursor = cursor.map(|text| bank_id(text).ok_or_else(unreadable));
        let search = self.search.as_deref().and_then(SearchKey::parse);
        let query = PageQuery::default().sized(size).searching(search);
        Ok(query
            .filtered(filter(self.archived))
            .after(cursor.transpose()?))
    }
}

/// The id in `text`: a client's UUID v7, or the derived one of a known bank.
pub(super) fn bank_id(text: &str) -> Option<BankId> {
    let parsed = Uuid::parse_str(text).ok();
    parsed
        .filter(|uuid| matches!(uuid.get_version_num(), 5 | 7))
        .map(BankId::from)
}

/// The name in `text`.
pub(super) fn name(text: &str) -> Result<BankName, Failure> {
    BankName::parse(text).map_err(|_| ErrorCode::InvalidName.naming("name"))
}

/// The body, unless it cannot be read.
pub(super) fn read<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    body.map(|Json(body)| body)
}

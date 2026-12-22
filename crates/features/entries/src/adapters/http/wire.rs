//! The JSON and the query of requests and responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::Uuid;
use muninn_shared::http::{ErrorCode, Failure, etag};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::application::{Filter, Page, PageQuery, PageSize};
use crate::domain::{Name, TagId, TagProfile, TagState};

/// A new tag.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CreateTagBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) tag_id: String,
    /// 1 to 50 characters, unique ignoring case, accents and extra spaces.
    pub(super) name: String,
}

/// Another name for a tag.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RenameTagBody {
    /// 1 to 50 characters, unique ignoring case, accents and extra spaces.
    pub(super) name: String,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The version an action saw.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct VersionBody {
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// Serializes the state as the boolean `archived`.
mod archived_flag {
    use serde::Serializer;

    use crate::domain::TagState;

    pub(super) fn serialize<S: Serializer>(
        state: impl std::borrow::Borrow<TagState>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*state.borrow() == TagState::Archived)
    }
}

/// A tag.
#[derive(Serialize, ToSchema)]
pub(super) struct TagResource {
    #[serde(rename = "id")]
    tag_id: String,
    name: String,
    /// An archived tag stays on old entries and is not offered for new ones.
    #[serde(rename = "archived", serialize_with = "archived_flag::serialize")]
    #[schema(value_type = bool)]
    state: TagState,
    version: u64,
}

impl From<&TagProfile> for TagResource {
    fn from(tag: &TagProfile) -> Self {
        Self {
            tag_id: tag.key().tag_id().to_string(),
            name: tag.name().as_str().to_owned(),
            state: tag.state(),
            version: tag.version().get().get(),
        }
    }
}

/// A page of tags, newest first.
#[derive(Serialize, ToSchema)]
pub(super) struct TagList {
    items: Vec<TagResource>,
    /// The `cursor` of the next page, `null` on the last one.
    #[schema(required = true)]
    next: Option<String>,
}

impl From<&Page> for TagList {
    fn from(page: &Page) -> Self {
        Self {
            items: page.items().iter().map(TagResource::from).collect(),
            next: page.next().map(|tag_id| tag_id.to_string()),
        }
    }
}

/// Which tags to list.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct ListTags {
    /// `true` for the archived tags only, `false` for the active ones only, absent for all.
    archived: Option<bool>,
    /// How many, from 1 to 100. 50 when absent.
    limit: Option<u32>,
    /// The `next` of the page before.
    cursor: Option<String>,
}

const fn filter(archived: Option<bool>) -> Filter {
    match archived {
        None => Filter::All,
        Some(true) => Filter::Only(TagState::Archived),
        Some(false) => Filter::Only(TagState::Active),
    }
}

/// The id in `text`, which must be a UUID v7.
pub(super) fn tag_id(text: &str) -> Option<TagId> {
    let parsed = Uuid::parse_str(text).ok();
    parsed
        .filter(|uuid| uuid.get_version_num() == 7)
        .map(TagId::from)
}

impl ListTags {
    /// What the use case is asked for.
    pub(super) fn query(&self) -> Result<PageQuery, Failure> {
        let size = self
            .limit
            .map_or_else(|| Some(PageSize::default()), PageSize::new);
        let size = size.ok_or_else(|| ErrorCode::InvalidRequest.naming("limit"))?;
        let unreadable = || ErrorCode::InvalidRequest.naming("cursor");
        let cursor = self.cursor.as_deref();
        let cursor = cursor.map(|text| tag_id(text).ok_or_else(unreadable));
        Ok(PageQuery::new(filter(self.archived), size).after(cursor.transpose()?))
    }
}

/// The name in `text`.
pub(super) fn name(text: &str) -> Result<Name, Failure> {
    Name::parse(text).map_err(|_| ErrorCode::InvalidName.naming("name"))
}

/// A tag as the answer to a request for it, with its `ETag`.
pub(super) fn answer(tag: &TagProfile) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(tag.version()))]);
    (headers, Json(TagResource::from(tag)))
}

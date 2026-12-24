//! The JSON and the query of requests and responses. [`item_wire`] declares those of a kind,
//! with its names and words.

use muninn_core::Uuid;
use muninn_shared::http::{ColorKey, ErrorCode, Failure, IconKey};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::application::{Filter, PageQuery, PageSize};
use crate::domain::{ItemState, Name, SearchKey};

/// The version an action saw.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct VersionBody {
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The icon to draw an item with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeIconBody {
    /// The icon, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<IconKey>)]
    pub(super) icon: Option<String>,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The color to tint an item with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeColorBody {
    /// The color, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<ColorKey>)]
    pub(super) color: Option<String>,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// Serializes the state as the boolean `archived`.
pub(super) mod archived_flag {
    use serde::Serializer;

    use crate::domain::ItemState;

    pub(in crate::adapters::http) fn serialize<S: Serializer>(
        state: impl std::borrow::Borrow<ItemState>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*state.borrow() == ItemState::Archived)
    }
}

/// What a list request asked, whatever the kind.
pub(super) struct Listing {
    archived: Option<bool>,
    limit: Option<u32>,
    cursor: Option<String>,
    search: Option<String>,
}

const fn filter(archived: Option<bool>) -> Filter {
    match archived {
        None => Filter::All,
        Some(true) => Filter::Only(ItemState::Archived),
        Some(false) => Filter::Only(ItemState::Active),
    }
}

/// The id in `text`, which must be a UUID v7.
pub(super) fn item_id<I: From<Uuid>>(text: &str) -> Option<I> {
    let parsed = Uuid::parse_str(text).ok();
    parsed
        .filter(|uuid| uuid.get_version_num() == 7)
        .map(I::from)
}

impl Listing {
    pub(super) const fn new(
        archived: Option<bool>,
        limit: Option<u32>,
        cursor: Option<String>,
    ) -> Self {
        Self {
            archived,
            limit,
            cursor,
            search: None,
        }
    }

    /// The same, showing only the names holding `search`. A blank one searches nothing.
    pub(super) fn matching(mut self, search: Option<String>) -> Self {
        self.search = search;
        self
    }

    /// What the use case is asked for.
    pub(super) fn query<I: Copy + From<Uuid>>(&self) -> Result<PageQuery<I>, Failure> {
        let size = self
            .limit
            .map_or_else(|| Some(PageSize::default()), PageSize::new);
        let size = size.ok_or_else(|| ErrorCode::InvalidRequest.naming("limit"))?;
        let unreadable = || ErrorCode::InvalidRequest.naming("cursor");
        let cursor = self.cursor.as_deref();
        let cursor = cursor.map(|text| item_id(text).ok_or_else(unreadable));
        let search = self.search.as_deref().and_then(SearchKey::parse);
        let query = PageQuery::new(filter(self.archived), size).matching(search);
        Ok(query.after(cursor.transpose()?))
    }
}

/// The name in `text`.
pub(super) fn name(text: &str) -> Result<Name, Failure> {
    Name::parse(text).map_err(|_| ErrorCode::InvalidName.naming("name"))
}

macro_rules! item_wire {
    (
        $kind:ty, $create:ident, $rename:ident, $resource:ident, $list:ident, $query:ident,
        filter: $filter:literal,
        new: $new:literal, renamed: $renamed:literal, one: $one:literal,
        archived: $kept:literal, page: $page:literal $(,)?
    ) => {
        #[doc = $new]
        #[derive(Deserialize, ToSchema)]
        #[serde(deny_unknown_fields)]
        pub(super) struct $create {
            /// A UUID v7 the client chose.
            #[serde(rename = "id")]
            item_id: String,
            /// 1 to 50 characters, unique ignoring case, accents and extra spaces.
            name: String,
            #[schema(value_type = Option<IconKey>)]
            icon: Option<String>,
            #[schema(value_type = Option<ColorKey>)]
            color: Option<String>,
        }

        #[doc = $renamed]
        #[derive(Deserialize, ToSchema)]
        #[serde(deny_unknown_fields)]
        pub(super) struct $rename {
            /// 1 to 50 characters, unique ignoring case, accents and extra spaces.
            name: String,
            /// The version the request saw, unless sent as `If-Match`.
            version: Option<u64>,
        }

        #[doc = $one]
        #[derive(Serialize, ToSchema)]
        pub(super) struct $resource {
            #[serde(rename = "id")]
            item_id: String,
            name: String,
            #[schema(required = true, value_type = Option<IconKey>)]
            icon: Option<&'static str>,
            #[schema(required = true, value_type = Option<ColorKey>)]
            color: Option<&'static str>,
            #[doc = $kept]
            #[serde(rename = "archived", serialize_with = "archived_flag::serialize")]
            #[schema(value_type = bool)]
            state: ItemState,
            version: u64,
        }

        impl From<&ItemProfile<$kind>> for $resource {
            fn from(item: &ItemProfile<$kind>) -> Self {
                Self {
                    item_id: item.key().item_id().to_string(),
                    name: item.name().as_str().to_owned(),
                    icon: item.icon().map(muninn_core::icon::Icon::key),
                    color: item.color().map(muninn_core::color::Color::key),
                    state: item.state(),
                    version: item.version().get().get(),
                }
            }
        }

        #[doc = $page]
        #[derive(Serialize, ToSchema)]
        pub(super) struct $list {
            items: Vec<$resource>,
            /// The `cursor` of the next page, `null` on the last one.
            #[schema(required = true)]
            next: Option<String>,
        }

        impl From<&Page<$kind>> for $list {
            fn from(page: &Page<$kind>) -> Self {
                Self {
                    items: page.items().iter().map($resource::from).collect(),
                    next: page.next().map(|item_id| item_id.to_string()),
                }
            }
        }

        /// Which items to list.
        #[derive(Deserialize, IntoParams)]
        #[serde(deny_unknown_fields)]
        #[into_params(parameter_in = Query)]
        pub(super) struct $query {
            #[doc = $filter]
            archived: Option<bool>,
            /// How many, from 1 to 100. 50 when absent.
            limit: Option<u32>,
            /// The `next` of the page before.
            cursor: Option<String>,
            /// Part of the name, ignoring case, accents and extra spaces.
            search: Option<String>,
        }

        impl From<$query> for Listing {
            fn from(asked: $query) -> Self {
                Self::new(asked.archived, asked.limit, asked.cursor).matching(asked.search)
            }
        }

        impl From<$create> for NewItem {
            fn from(body: $create) -> Self {
                Self::new(body.item_id, body.name, body.icon).tinted(body.color)
            }
        }

        impl From<$rename> for Renaming {
            fn from(body: $rename) -> Self {
                Self::new(body.name, body.version)
            }
        }
    };
}

pub(super) use item_wire;

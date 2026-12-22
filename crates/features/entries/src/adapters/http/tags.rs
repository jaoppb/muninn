//! `/tags`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{FromRef, Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{Actor, ErrorBody, Failure};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::TagService;
use super::extract::{Caller, Target};
use super::handlers::item_handlers;
use super::serve::{self, Kinded, NewItem, Renaming, answer, read};
use super::wire::{Listing, VersionBody, archived_flag, item_wire};
use crate::application::Page;
use crate::domain::{ItemProfile, ItemState, TagKind};

item_wire!(
    TagKind, CreateTagBody, RenameTagBody, TagResource, TagList, ListTags,
    filter: "`true` for the archived tags only, `false` for the active ones only, absent for all.",
    new: "A new tag.",
    renamed: "Another name for a tag.",
    one: "A tag.",
    archived: "An archived tag stays on old entries and is not offered for new ones.",
    page: "A page of tags, newest first.",
);

item_handlers!(
    service: TagService,
    wire: CreateTagBody, RenameTagBody, TagResource, TagList, ListTags,
    paths: "/tags", "/tags/{id}", "/tags/{id}/rename", "/tags/{id}/archive",
        "/tags/{id}/unarchive",
    operations: "list", "create", "get", "rename", "archive", "unarchive",
    docs: "The person's tags, newest first.", "Create a tag.", "One tag.",
        "Rename a tag, everywhere it is used.",
        "Stop offering a tag for new entries. It stays on old ones.",
        "Offer an archived tag again.",
    words: "The tag", "The tag as it is now", "The new tag",
    codes: "`tag_already_archived`", "`tag_not_archived`",
);

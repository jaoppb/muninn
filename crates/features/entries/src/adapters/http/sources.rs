//! `/sources`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{FromRef, Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{Actor, ColorKey, ErrorBody, Failure, IconKey};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use super::SourceService;
use super::extract::{Caller, Target};
use super::handlers::item_handlers;
use super::serve::{self, Kinded, NewItem, Renaming, answer, read};
use super::wire::{
    ChangeColorBody, ChangeIconBody, Listing, VersionBody, item_wire,
};
use crate::application::Page;
use crate::domain::{ItemProfile, SourceKind};

item_wire!(
    SourceKind, CreateSourceBody, RenameSourceBody, SourceResource, SourceList, ListSources,
    filter: "`true` for the archived sources only, `false` for the active ones only, absent for all.",
    new: "A new source.",
    renamed: "Another name for a source.",
    one: "A source.",
    archived: "When it was archived, `null` while it is not. An archived source stays on old incomes and is not offered for new ones.",
    page: "A page of sources, newest first.",
);

item_handlers!(
    service: SourceService,
    wire: CreateSourceBody, RenameSourceBody, SourceResource, SourceList, ListSources,
    paths: "/sources", "/sources/{id}", "/sources/{id}/rename", "/sources/{id}/archive",
        "/sources/{id}/unarchive", "/sources/{id}/change-icon", "/sources/{id}/change-color",
    operations: "list_sources", "create_source", "get_source", "rename_source",
        "archive_source", "unarchive_source", "change_source_icon", "change_source_color",
    docs: "The person's sources, newest first.", "Create a source.", "One source.",
        "Rename a source, everywhere it is used.",
        "Stop offering a source for new incomes. It stays on old ones.",
        "Offer an archived source again.",
        "Pick another icon for a source, or none.",
        "Pick another color for a source, or none.",
    words: "The source", "The source as it is now", "The new source",
    codes: "`source_already_archived`", "`source_not_archived`",
);

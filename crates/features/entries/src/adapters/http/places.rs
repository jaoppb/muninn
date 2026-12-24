//! `/places`.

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

use super::PlaceService;
use super::extract::{Caller, Target};
use super::handlers::item_handlers;
use super::serve::{self, Kinded, NewItem, Renaming, answer, read};
use super::wire::{
    ChangeColorBody, ChangeIconBody, Listing, VersionBody, item_wire,
};
use crate::application::Page;
use crate::domain::{ItemProfile, PlaceKind};

item_wire!(
    PlaceKind, CreatePlaceBody, RenamePlaceBody, PlaceResource, PlaceList, ListPlaces,
    filter: "`true` for the archived places only, `false` for the active ones only, absent for all.",
    new: "A new place.",
    renamed: "Another name for a place.",
    one: "A place.",
    archived: "When it was archived, `null` while it is not. An archived place stays on old expenses and is not offered for new ones.",
    page: "A page of places, newest first.",
);

item_handlers!(
    service: PlaceService,
    wire: CreatePlaceBody, RenamePlaceBody, PlaceResource, PlaceList, ListPlaces,
    paths: "/places", "/places/{id}", "/places/{id}/rename", "/places/{id}/archive",
        "/places/{id}/unarchive", "/places/{id}/change-icon", "/places/{id}/change-color",
    operations: "list_places", "create_place", "get_place", "rename_place",
        "archive_place", "unarchive_place", "change_place_icon", "change_place_color",
    docs: "The person's places, newest first.", "Create a place.", "One place.",
        "Rename a place, everywhere it is used.",
        "Stop offering a place for new expenses. It stays on old ones.",
        "Offer an archived place again.",
        "Pick another icon for a place, or none.",
        "Pick another color for a place, or none.",
    words: "The place", "The place as it is now", "The new place",
    codes: "`place_already_archived`", "`place_not_archived`",
);

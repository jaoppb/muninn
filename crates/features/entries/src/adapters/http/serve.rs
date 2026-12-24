//! What each endpoint does, for any kind. The handlers of a kind add its paths and words.

use axum::Json;
use axum::extract::Query;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, Actor, ErrorCode, Failure, color, etag, icon};
use serde::Serialize;

use super::HttpKind;
use super::extract::{Caller, Target, key};
use super::refusal::{refusal, refused};
use super::wire::{ChangeColorBody, ChangeIconBody, Listing, item_id, name};
use crate::adapters::sqlite::SqliteItems;
use crate::application::{ItemBook, ItemEdit, Page};
use crate::domain::{ItemProfile, Label};

type Book<K> = ItemBook<SqliteItems<K>>;

/// The kind a service works on.
pub(super) trait Kinded {
    type Kind: HttpKind;
}

impl<K: HttpKind> Kinded for Book<K> {
    type Kind = K;
}

/// The body, unless it cannot be read.
pub(super) fn read<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    body.map(|Json(body)| body)
}

/// The id, name, icon and color of a new item, as the body sends them.
pub(super) struct NewItem {
    item_id: String,
    name: String,
    icon: Option<String>,
    color: Option<String>,
}

impl NewItem {
    pub(super) const fn new(item_id: String, name: String, icon: Option<String>) -> Self {
        Self {
            item_id,
            name,
            icon,
            color: None,
        }
    }

    /// The same item in `color`.
    pub(super) fn tinted(self, color: Option<String>) -> Self {
        Self { color, ..self }
    }
}

/// The new name of an item, and the version the body states.
pub(super) struct Renaming {
    name: String,
    version: Option<u64>,
}

impl Renaming {
    pub(super) const fn new(name: String, version: Option<u64>) -> Self {
        Self { name, version }
    }
}

/// An item as the answer to a request for it, with its `ETag`.
pub(super) fn answer<'item, K, R>(item: &'item ItemProfile<K>) -> impl IntoResponse + use<K, R>
where
    K: HttpKind,
    R: Serialize + From<&'item ItemProfile<K>>,
{
    let headers = AppendHeaders([(header::ETAG, etag(item.version()))]);
    (headers, Json(R::from(item)))
}

pub(super) async fn list<K: HttpKind>(
    service: &Book<K>,
    actor: Actor,
    asked: Result<Query<impl Into<Listing>>, QueryRejection>,
) -> Result<Page<K>, Failure> {
    let Query(asked) = asked.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let page = service.list(actor.user(), asked.into().query()?).await;
    page.map_err(|error| refusal::<K>(&error))
}

/// Where an item is.
pub(super) fn location<K: HttpKind>(item: &ItemProfile<K>) -> String {
    format!("{API_BASE}/{}/{}", K::COLLECTION, item.key().item_id())
}

pub(super) async fn create<K: HttpKind>(
    service: &Book<K>,
    caller: Caller,
    new: NewItem,
) -> Result<ItemProfile<K>, Failure> {
    let unreadable = || ErrorCode::InvalidRequest.naming("id");
    let item_id: K::ItemId = item_id(&new.item_id).ok_or_else(unreadable)?;
    let request = caller.about(item_id);
    let label = Label::new(name(&new.name)?, icon(new.icon.as_deref())?);
    let label = label.tinted(color(new.color.as_deref())?);
    let item = service.create(request, label).await;
    item.map_err(|error| refusal::<K>(&error))
}

pub(super) async fn get<K: HttpKind>(
    service: &Book<K>,
    actor: Actor,
    path: Result<axum::extract::Path<String>, PathRejection>,
) -> Result<ItemProfile<K>, Failure> {
    let item = service.get(key(actor, path)?).await;
    item.map_err(|error| refusal::<K>(&error))
}

pub(super) async fn rename<K: HttpKind>(
    service: &Book<K>,
    target: Target<K>,
    body: Renaming,
) -> Result<ItemProfile<K>, Failure> {
    let seen = target.seen(body.version)?;
    let edit = ItemEdit::new(target.request(), seen.version());
    let item = service.rename(edit, name(&body.name)?).await;
    item.map_err(|error| refused::<K>(&error, seen))
}

pub(super) async fn change_icon<K: HttpKind>(
    service: &Book<K>,
    target: Target<K>,
    body: ChangeIconBody,
) -> Result<ItemProfile<K>, Failure> {
    let seen = target.seen(body.version)?;
    let edit = ItemEdit::new(target.request(), seen.version());
    let item = service.change_icon(edit, icon(body.icon.as_deref())?).await;
    item.map_err(|error| refused::<K>(&error, seen))
}

pub(super) async fn change_color<K: HttpKind>(
    service: &Book<K>,
    target: Target<K>,
    body: ChangeColorBody,
) -> Result<ItemProfile<K>, Failure> {
    let seen = target.seen(body.version)?;
    let edit = ItemEdit::new(target.request(), seen.version());
    let item = service
        .change_color(edit, color(body.color.as_deref())?)
        .await;
    item.map_err(|error| refused::<K>(&error, seen))
}

pub(super) async fn archive<K: HttpKind>(
    service: &Book<K>,
    target: Target<K>,
    version: Option<u64>,
) -> Result<ItemProfile<K>, Failure> {
    let seen = target.seen(version)?;
    let edit = ItemEdit::new(target.request(), seen.version());
    let item = service.archive(edit).await;
    item.map_err(|error| refused::<K>(&error, seen))
}

pub(super) async fn unarchive<K: HttpKind>(
    service: &Book<K>,
    target: Target<K>,
    version: Option<u64>,
) -> Result<ItemProfile<K>, Failure> {
    let seen = target.seen(version)?;
    let edit = ItemEdit::new(target.request(), seen.version());
    let item = service.unarchive(edit).await;
    item.map_err(|error| refused::<K>(&error, seen))
}

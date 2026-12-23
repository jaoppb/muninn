//! What a handler takes from the request besides its body.

use axum::extract::rejection::PathRejection;
use axum::extract::{Extension, FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::ids::CorrelationId;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};

use super::wire::item_id;
use crate::application::ItemRequest;
use crate::domain::{ItemKey, ItemKind};

/// The signed-in person and the request they make.
pub(super) struct Caller {
    actor: Actor,
    correlation: CorrelationId,
}

impl Caller {
    /// The signed-in person.
    pub(super) const fn actor(&self) -> Actor {
        self.actor
    }

    /// The request they make.
    pub(super) const fn correlation(&self) -> CorrelationId {
        self.correlation
    }

    /// This request, about their item `item_id`.
    pub(super) const fn about<K: ItemKind>(&self, item_id: K::ItemId) -> ItemRequest<K> {
        ItemRequest::new(ItemKey::new(self.actor.user(), item_id), self.correlation)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Caller {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let found = Extension::<CorrelationId>::from_request_parts(parts, state).await;
        let Extension(correlation) = found.map_err(|_| ErrorCode::InternalError)?;
        Ok(Self { actor, correlation })
    }
}

/// The item the path names, as the actor sees it. No item has an id that is not a UUID v7.
pub(super) fn key<K: ItemKind>(
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<ItemKey<K>, Failure> {
    let found = path.ok().and_then(|Path(text)| item_id(&text));
    found
        .map(|item_id| ItemKey::new(actor.user(), item_id))
        .ok_or_else(|| ErrorCode::NotFound.into())
}

/// The item an action is on, and the headers that may state the version it saw.
pub(super) struct Target<K: ItemKind> {
    request: ItemRequest<K>,
    headers: HeaderMap,
}

impl<K: ItemKind> Target<K> {
    pub(super) const fn request(&self) -> ItemRequest<K> {
        self.request
    }

    /// The version the action saw, from the body field or `If-Match`.
    pub(super) fn seen(&self, body: Option<u64>) -> Result<Precondition, Failure> {
        Precondition::stated(body, &self.headers)
    }
}

impl<S: Send + Sync, K: ItemKind> FromRequestParts<S> for Target<K> {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let caller = Caller::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        let key = key::<K>(caller.actor, path)?;
        Ok(Self {
            request: caller.about(key.item_id()),
            headers: parts.headers.clone(),
        })
    }
}

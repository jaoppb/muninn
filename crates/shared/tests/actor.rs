//! The extractor handlers take to know who is acting.

use std::error::Error;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use axum::routing::get;
use muninn_core::Uuid;
use muninn_core::ids::UserId;
use muninn_shared::http::Actor;
use tower::ServiceExt as _;

async fn whoami(actor: Actor) -> String {
    actor.user().to_string()
}

/// What a handler taking an [`Actor`] answers to a request carrying `actor`.
fn answered(actor: Option<Actor>) -> Result<(StatusCode, String), Box<dyn Error>> {
    let builder = Request::builder().uri("/");
    let builder = actor
        .into_iter()
        .fold(builder, axum::http::request::Builder::extension);
    let request = builder.body(Body::empty())?;
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async {
        let response = Router::new()
            .route("/", get(whoami))
            .oneshot(request)
            .await?;
        let status = response.status();
        let body = to_bytes(response.into_body(), 256).await?;
        Ok((status, String::from_utf8(body.to_vec())?))
    })
}

#[test]
fn a_handler_gets_the_authenticated_user_and_nothing_otherwise() {
    let user = UserId::from(Uuid::from_u128(7));
    let (status, body) = answered(Some(Actor::new(user))).unwrap();
    assert_eq!((status, body), (StatusCode::OK, user.to_string()));
    let (status, body) = answered(None).unwrap();
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains("unauthenticated"), "{body}");
}

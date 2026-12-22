//! The `OpenAPI` document generated from the routes (ADR 0011).

use std::error::Error;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use muninn::openapi::document;
use muninn::router::router;
use muninn_shared::config::RequestIdPolicy;
use serde_json::{Value, json};
use tower::ServiceExt as _;

#[cfg(test)]
pub mod support;

type Outcome<T> = Result<T, Box<dyn Error>>;

fn generated() -> Outcome<Value> {
    Ok(serde_json::from_str(&document()?)?)
}

fn status_of(path: &str) -> Outcome<StatusCode> {
    let app = router(RequestIdPolicy::Generate, support::store()?.1);
    let request = Request::builder().uri(path).body(Body::empty())?;
    let runtime = tokio::runtime::Runtime::new()?;
    Ok(runtime.block_on(app.oneshot(request))?.status())
}

#[test]
fn the_document_lists_the_health_routes_the_server_answers() {
    let document = generated().unwrap();
    let paths = document["paths"].as_object().unwrap();
    let mut listed: Vec<_> = paths.keys().map(String::as_str).collect();
    listed.sort_unstable();
    assert_eq!(listed, ["/api/v1/health/live", "/api/v1/health/ready"]);
    for path in listed {
        assert_eq!(status_of(path).unwrap(), StatusCode::OK, "{path}");
    }
}

#[test]
fn readiness_documents_the_error_body_of_its_503() {
    let document = generated().unwrap();
    let responses = &document["paths"]["/api/v1/health/ready"]["get"]["responses"];
    assert_eq!(
        responses["503"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/ErrorBody"
    );
}

#[test]
fn error_codes_are_an_open_list_so_a_new_one_breaks_no_client() {
    let document = generated().unwrap();
    let code = &document["components"]["schemas"]["ErrorCode"];
    assert_eq!(code["type"], "string");
    assert_eq!(code.get("enum"), None);
    assert_eq!(
        code["x-extensible-enum"],
        json!([
            "not_found",
            "method_not_allowed",
            "internal_error",
            "unavailable"
        ])
    );
}

#[test]
fn the_document_version_does_not_follow_the_release() {
    assert_eq!(generated().unwrap()["info"]["version"], "1");
}

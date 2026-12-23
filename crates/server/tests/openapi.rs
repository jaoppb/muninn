//! The `OpenAPI` document generated from the routes (ADR 0011).

use std::error::Error;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use muninn::openapi::document;
use muninn::router::router;
use muninn_shared::config::{Registration, RequestIdPolicy};
use serde_json::{Value, json};
use tower::ServiceExt as _;

#[cfg(test)]
pub mod support;

type Outcome<T> = Result<T, Box<dyn Error>>;

fn generated() -> Outcome<Value> {
    Ok(serde_json::from_str(&document()?)?)
}

fn status_of(path: &str) -> Outcome<StatusCode> {
    let state = support::app_in(&support::directory()?, Registration::Closed)?;
    let app = router(
        RequestIdPolicy::Generate,
        support::edge("http://localhost", &[])?,
        state,
    );
    let request = Request::builder().uri(path).body(Body::empty())?;
    let runtime = tokio::runtime::Runtime::new()?;
    Ok(runtime.block_on(app.oneshot(request))?.status())
}

/// Every path of the API.
const PATHS: [&str; 31] = [
    "/api/v1/accounts",
    "/api/v1/accounts/{id}",
    "/api/v1/accounts/{id}/archive",
    "/api/v1/accounts/{id}/correct-opening",
    "/api/v1/accounts/{id}/rename",
    "/api/v1/expenses",
    "/api/v1/expenses/{id}",
    "/api/v1/expenses/{id}/amend",
    "/api/v1/expenses/{id}/void",
    "/api/v1/health/live",
    "/api/v1/health/ready",
    "/api/v1/places",
    "/api/v1/places/{id}",
    "/api/v1/places/{id}/archive",
    "/api/v1/places/{id}/rename",
    "/api/v1/places/{id}/unarchive",
    "/api/v1/registration",
    "/api/v1/sessions",
    "/api/v1/sessions/current",
    "/api/v1/sessions/current/sign-out",
    "/api/v1/sources",
    "/api/v1/sources/{id}",
    "/api/v1/sources/{id}/archive",
    "/api/v1/sources/{id}/rename",
    "/api/v1/sources/{id}/unarchive",
    "/api/v1/tags",
    "/api/v1/tags/{id}",
    "/api/v1/tags/{id}/archive",
    "/api/v1/tags/{id}/rename",
    "/api/v1/tags/{id}/unarchive",
    "/api/v1/users",
];

#[test]
fn the_document_lists_every_route_the_server_answers() {
    let document = generated().unwrap();
    let paths = document["paths"].as_object().unwrap();
    let mut listed: Vec<_> = paths.keys().map(String::as_str).collect();
    listed.sort_unstable();
    assert_eq!(listed, PATHS);
    for path in listed.iter().filter(|path| path.contains("/health/")) {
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

/// Every error code, in the order the document lists them.
const CODES: &str = "not_found method_not_allowed internal_error unavailable invalid_request
    invalid_credentials unauthenticated registration_closed invalid_setup_token email_taken
    already_exists invalid_email password_too_short password_too_long password_is_email
    origin_refused invalid_csrf_token unsupported_media_type too_many_requests payload_too_large
    version_conflict precondition_failed precondition_required invalid_name name_taken
    tag_already_archived tag_not_archived account_archived unknown_currency currency_mismatch
    place_already_archived place_not_archived source_already_archived source_not_archived
    unknown_account unknown_place unknown_tag place_archived tag_archived entry_voided
    invalid_amount invalid_note too_many_tags";

#[test]
fn error_codes_are_an_open_list_so_a_new_one_breaks_no_client() {
    let document = generated().unwrap();
    let code = &document["components"]["schemas"]["ErrorCode"];
    assert_eq!(code["type"], "string");
    assert_eq!(code.get("enum"), None);
    let listed: Vec<_> = CODES.split_whitespace().collect();
    assert_eq!(code["x-extensible-enum"], json!(listed));
}

#[test]
fn the_document_version_does_not_follow_the_release() {
    assert_eq!(generated().unwrap()["info"]["version"], "1");
}

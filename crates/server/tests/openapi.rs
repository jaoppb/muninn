//! The `OpenAPI` document generated from the routes (ADR 0011).

use std::error::Error;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use muninn::openapi::document;
use muninn::router::router;
use muninn_shared::config::{Registration, RequestIdPolicy};
use muninn_shared::http::API_BASE;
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

/// Every path of the API, relative to the base the `servers` entry states.
const PATHS: [&str; 74] = [
    "/accounts",
    "/accounts/{id}",
    "/accounts/{id}/archive",
    "/accounts/{id}/change-color",
    "/accounts/{id}/change-icon",
    "/accounts/{id}/correct-opening",
    "/accounts/{id}/entries",
    "/accounts/{id}/rename",
    "/accounts/{id}/transfers",
    "/banks",
    "/banks/{id}",
    "/banks/{id}/archive",
    "/banks/{id}/change-color",
    "/banks/{id}/change-icon",
    "/banks/{id}/rename",
    "/banks/{id}/unarchive",
    "/cards",
    "/cards/{id}",
    "/cards/{id}/archive",
    "/cards/{id}/change-color",
    "/cards/{id}/change-icon",
    "/cards/{id}/change-installment-refund",
    "/cards/{id}/edit",
    "/cards/{id}/statements",
    "/cards/{id}/statements/{closing}",
    "/cards/{id}/statements/{closing}/change-due-date",
    "/cards/{id}/statements/{closing}/pay",
    "/cards/{id}/statements/{closing}/void-payment",
    "/entries",
    "/expenses",
    "/expenses/{id}",
    "/expenses/{id}/amend",
    "/expenses/{id}/void",
    "/health/live",
    "/health/ready",
    "/incomes",
    "/incomes/{id}",
    "/incomes/{id}/amend",
    "/incomes/{id}/void",
    "/months/{month}",
    "/places",
    "/places/{id}",
    "/places/{id}/archive",
    "/places/{id}/change-color",
    "/places/{id}/change-icon",
    "/places/{id}/rename",
    "/places/{id}/unarchive",
    "/refunds",
    "/refunds/{id}",
    "/refunds/{id}/amend",
    "/refunds/{id}/void",
    "/registration",
    "/sessions",
    "/sessions/current",
    "/sessions/current/sign-out",
    "/sources",
    "/sources/{id}",
    "/sources/{id}/archive",
    "/sources/{id}/change-color",
    "/sources/{id}/change-icon",
    "/sources/{id}/rename",
    "/sources/{id}/unarchive",
    "/tags",
    "/tags/{id}",
    "/tags/{id}/archive",
    "/tags/{id}/change-color",
    "/tags/{id}/change-icon",
    "/tags/{id}/rename",
    "/tags/{id}/unarchive",
    "/transfers",
    "/transfers/{id}",
    "/transfers/{id}/amend",
    "/transfers/{id}/void",
    "/users",
];

#[test]
fn the_document_lists_every_route_the_server_answers() {
    let document = generated().unwrap();
    let paths = document["paths"].as_object().unwrap();
    let mut listed: Vec<_> = paths.keys().map(String::as_str).collect();
    listed.sort_unstable();
    assert_eq!(listed, PATHS);
    for path in listed.iter().filter(|path| path.contains("/health/")) {
        let served = format!("{API_BASE}{path}");
        assert_eq!(status_of(&served).unwrap(), StatusCode::OK, "{served}");
    }
}

#[test]
fn the_base_of_the_api_is_stated_once_in_the_servers_entry() {
    assert_eq!(
        generated().unwrap()["servers"],
        json!([{ "url": "/api/v1" }])
    );
}

#[test]
fn readiness_documents_the_error_body_of_its_503() {
    let document = generated().unwrap();
    let responses = &document["paths"]["/health/ready"]["get"]["responses"];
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
    tag_already_archived tag_not_archived account_archived card_archived invalid_day
    unknown_currency currency_mismatch
    place_already_archived place_not_archived source_already_archived source_not_archived
    unknown_account unknown_card statement_closed unknown_place unknown_source unknown_tag place_archived source_archived
    tag_archived entry_voided
    invalid_amount invalid_note too_many_tags method_not_accepted same_account transfer_voided
    unknown_icon unknown_color bank_already_archived bank_not_archived statement_open payment_date_outside_statement carry_before_closing
    payment_exceeds_outstanding carry_below_remainder payment_voided next_statement_paid
    due_date_before_closing
    unknown_bank archived_bank unknown_card_product invalid_last_four \
    unknown_expense expense_voided not_a_card_purchase expense_refunded refund_before_purchase \
    refund_exceeds_purchase refund_voided";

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

//! The `OpenAPI` document generated from the routes (ADR 0017).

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
const PATHS: [&str; 83] = [
    "/accounts",
    "/accounts/{id}",
    "/accounts/{id}/archived",
    "/accounts/{id}/color",
    "/accounts/{id}/entries",
    "/accounts/{id}/icon",
    "/accounts/{id}/name",
    "/accounts/{id}/opening",
    "/accounts/{id}/transfers",
    "/banks",
    "/banks/{id}",
    "/banks/{id}/archived",
    "/banks/{id}/color",
    "/banks/{id}/icon",
    "/banks/{id}/name",
    "/cards",
    "/cards/{id}",
    "/cards/{id}/archived",
    "/cards/{id}/color",
    "/cards/{id}/details",
    "/cards/{id}/icon",
    "/cards/{id}/installment-refund",
    "/cards/{id}/statements",
    "/cards/{id}/statements/{closing}",
    "/cards/{id}/statements/{closing}/due-date",
    "/cards/{id}/statements/{closing}/payments",
    "/cards/{id}/statements/{closing}/payments/{paymentId}",
    "/cards/{id}/statements/{closing}/payments/{paymentId}/voided",
    "/entries",
    "/expenses",
    "/expenses/{id}",
    "/expenses/{id}/voided",
    "/health/live",
    "/health/ready",
    "/incomes",
    "/incomes/{id}",
    "/incomes/{id}/voided",
    "/months/{month}",
    "/occurrences",
    "/places",
    "/places/{id}",
    "/places/{id}/archived",
    "/places/{id}/color",
    "/places/{id}/icon",
    "/places/{id}/name",
    "/preferences",
    "/preferences/locale",
    "/preferences/theme",
    "/preferences/time-zone",
    "/recurrences",
    "/recurrences/{id}",
    "/recurrences/{id}/dates",
    "/recurrences/{id}/ended",
    "/recurrences/{id}/occurrences",
    "/recurrences/{id}/occurrences/{period}",
    "/recurrences/{id}/occurrences/{period}/adjustment",
    "/recurrences/{id}/occurrences/{period}/confirmed",
    "/recurrences/{id}/occurrences/{period}/skipped",
    "/recurrences/{id}/overdue/skipped",
    "/recurrences/{id}/paused",
    "/refunds",
    "/refunds/{id}",
    "/refunds/{id}/voided",
    "/registration",
    "/sessions",
    "/sessions/current",
    "/sources",
    "/sources/{id}",
    "/sources/{id}/archived",
    "/sources/{id}/color",
    "/sources/{id}/icon",
    "/sources/{id}/name",
    "/tags",
    "/tags/{id}",
    "/tags/{id}/archived",
    "/tags/{id}/color",
    "/tags/{id}/icon",
    "/tags/{id}/name",
    "/time-zones",
    "/transfers",
    "/transfers/{id}",
    "/transfers/{id}/voided",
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

/// Each operation with its method and path.
fn operations(document: &Value) -> Vec<(&str, &str, &Value)> {
    let paths = document["paths"].as_object().into_iter().flatten();
    let each = paths.flat_map(|(path, item)| {
        let item = item.as_object().into_iter().flatten();
        item.map(move |(method, operation)| (method.as_str(), path.as_str(), operation))
    });
    each.collect()
}

fn requires_if_match(operation: &Value) -> bool {
    let parameters = operation["parameters"].as_array().into_iter().flatten();
    let mut found = parameters.filter(|parameter| parameter["name"] == "If-Match");
    found.any(|parameter| parameter["required"] == true)
}

/// A `PUT`, a `DELETE` of anything but the session, and paying a statement change a record.
fn changes_a_record(method: &str, path: &str) -> bool {
    let paying = method == "post" && path.ends_with("/payments");
    let replacing = method == "put" || method == "delete";
    paying || (replacing && path != "/sessions/current")
}

#[test]
fn every_change_to_a_record_requires_the_version_in_if_match() {
    let document = generated().unwrap();
    for (method, path, operation) in operations(&document) {
        let required = changes_a_record(method, path);
        assert_eq!(requires_if_match(operation), required, "{method} {path}");
        let refused = operation["responses"].get("428").is_some();
        assert_eq!(refused, required, "{method} {path}");
    }
}

#[test]
fn no_request_body_states_a_version() {
    let document = generated().unwrap();
    let schemas = document["components"]["schemas"].as_object().unwrap();
    let bodies = schemas.iter().filter(|(name, _)| name.ends_with("Body"));
    for (name, schema) in bodies.filter(|(name, _)| *name != "ErrorBody") {
        assert!(!schema.to_string().contains("\"version\""), "{name}");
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
    invalid_amount invalid_note too_many_tags method_not_accepted field_not_accepted same_account transfer_voided
    unknown_icon unknown_color unknown_time_zone bank_already_archived bank_not_archived statement_open payment_date_outside_statement carry_before_closing
    payment_exceeds_outstanding carry_below_remainder payment_voided next_statement_paid
    due_date_before_closing
    unknown_bank archived_bank unknown_card_product invalid_last_four \
    unknown_expense expense_voided not_a_card_purchase expense_refunded refund_before_purchase \
    refund_exceeds_purchase refund_voided recurrence_already_paused recurrence_not_paused
    recurrence_ended starts_before_recurrence recurrence_kind_fixed no_rhythm_to_keep
    no_recurrence_date occurrence_confirmed occurrence_skipped occurrence_not_skipped
    overdue_choice_required";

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

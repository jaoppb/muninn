//! The HTTP surface, driven in process.

use std::error::Error;
use std::ffi::OsString;
use std::io::{self, Write};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use muninn::edge::Edge;
use muninn::router::{router, wrap};
use muninn_shared::config::{Config, Registration, RequestIdPolicy};
use muninn_shared::telemetry::{log_panics_by_location, subscriber};
use serde_json::{Value, json};
use tower::ServiceExt as _;
use tracing::subscriber::DefaultGuard;

#[cfg(test)]
pub mod support;

use support::server::{ANA, ANA_ID, with_ana};

type Outcome<T> = Result<T, Box<dyn Error>>;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Log {
    fn text(&self) -> String {
        let bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut log = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        log.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn json_logs(name: &str) -> Option<OsString> {
    match name {
        "MUNINN_DATABASE_PATH" => Some("muninn.db".into()),
        "MUNINN_PUBLIC_URL" => Some("http://localhost".into()),
        "MUNINN_MASTER_KEY_FILE" => Some("master.key".into()),
        "MUNINN_LOG_FORMAT" => Some("json".into()),
        _ => None,
    }
}

/// Captures this thread's log lines as JSON for as long as the guard lives.
fn capture() -> Outcome<(Log, DefaultGuard)> {
    let runtime = tokio::runtime::Runtime::new()?;
    let config = runtime.block_on(Config::from_lookup(json_logs))?;
    let log = Log::default();
    let writer = log.clone();
    let subscriber = subscriber(config.telemetry(), move || writer.clone());
    Ok((log, tracing::subscriber::set_default(subscriber)))
}

/// What the server answered to one request.
struct Answer {
    status: StatusCode,
    request_id: String,
    body: Value,
}

async fn send(app: Router, request: Request<Body>) -> Outcome<Answer> {
    let response = app.oneshot(request).await?;
    let status = response.status();
    let header = response.headers().get("x-request-id");
    let request_id = header.ok_or("no request id")?.to_str()?.to_owned();
    let bytes = to_bytes(response.into_body(), 1024).await?;
    Ok(Answer {
        status,
        request_id,
        body: serde_json::from_slice(&bytes)?,
    })
}

/// Runs on this thread, so the captured subscriber sees the request. `#[tokio::test]` expands to
/// lint exceptions the workspace forbids.
fn answer(app: Router, request: Request<Body>) -> Outcome<Answer> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    runtime.block_on(send(app, request))
}

fn request(method: &str, uri: &str) -> Outcome<Request<Body>> {
    let builder = Request::builder().method(method).uri(uri);
    Ok(builder.body(Body::empty())?)
}

fn edge() -> Outcome<Edge> {
    support::edge("http://localhost", &[])
}

fn app() -> Outcome<Router> {
    let state = support::app_in(&support::directory()?, Registration::Closed)?;
    Ok(router(RequestIdPolicy::Generate, edge()?, state))
}

#[test]
fn health_endpoints_answer_ok_without_version_information() {
    for uri in ["/api/v1/health/live", "/api/v1/health/ready"] {
        let answered = answer(app().unwrap(), request("GET", uri).unwrap()).unwrap();
        assert_eq!(answered.status, StatusCode::OK);
        assert_eq!(answered.body, json!({"status": "ok"}));
    }
}

#[test]
fn ready_answers_unavailable_when_the_database_cannot_be_queried() {
    let directory = support::directory().unwrap();
    let state = support::app_in(&directory, Registration::Closed).unwrap();
    let raw = rusqlite::Connection::open(directory.join("muninn.db")).unwrap();
    raw.execute_batch("DROP TABLE schema_migrations;").unwrap();
    let (log, _guard) = capture().unwrap();
    let app = router(RequestIdPolicy::Generate, edge().unwrap(), state);
    let answered = answer(app, request("GET", "/api/v1/health/ready").unwrap()).unwrap();
    assert_eq!(answered.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(answered.body, json!({"code": "unavailable", "params": {}}));
    assert!(log.text().contains("schema_migrations"));
}

#[test]
fn an_unknown_route_answers_not_found() {
    let answered = answer(app().unwrap(), request("GET", "/api/v1/nope").unwrap()).unwrap();
    assert_eq!(answered.status, StatusCode::NOT_FOUND);
    assert_eq!(answered.body, json!({"code": "not_found", "params": {}}));
}

#[test]
fn a_wrong_method_answers_method_not_allowed() {
    let sent = request("POST", "/api/v1/health/live").unwrap();
    let answered = answer(app().unwrap(), sent).unwrap();
    assert_eq!(answered.status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(
        answered.body,
        json!({"code": "method_not_allowed", "params": {}})
    );
}

async fn explode() {
    assert!(std::hint::black_box(false), "secret detail");
}

#[test]
fn a_panicking_handler_answers_internal_error_and_is_logged_as_500() {
    let (log, _guard) = capture().unwrap();
    log_panics_by_location();
    let routes = Router::new().route("/boom", get(explode));
    let app = wrap(routes, RequestIdPolicy::Generate, edge().unwrap());
    let answered = answer(app, request("GET", "/boom").unwrap()).unwrap();
    assert_eq!(answered.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        answered.body,
        json!({"code": "internal_error", "params": {}})
    );
    assert!(log.text().contains(r#""status":500"#));
    assert!(log.text().contains("tests/router.rs"));
    assert!(!log.text().contains("secret detail"));
}

#[test]
fn the_request_log_line_holds_only_the_allowed_fields() {
    let (built, (log, _guard)) = (app().unwrap(), capture().unwrap());
    let mut sent = request("GET", "/api/v1/health/live?token=hunter2").unwrap();
    let headers = sent.headers_mut();
    headers.insert("authorization", "Bearer hunter2".parse().unwrap());
    headers.insert("x-forwarded-for", "203.0.113.9".parse().unwrap());
    let peer: SocketAddr = "192.0.2.7:5000".parse().unwrap();
    sent.extensions_mut().insert(ConnectInfo(peer));
    let answered = answer(built, sent).unwrap();
    let line: Value = serde_json::from_str(log.text().trim()).unwrap();
    let fields = line["fields"].as_object().unwrap();
    let mut names: Vec<_> = fields.keys().map(String::as_str).collect();
    names.sort_unstable();
    let allowed = [
        "client_ip",
        "latency_us",
        "message",
        "method",
        "route",
        "status",
    ];
    assert_eq!(names, allowed);
    assert_eq!(line["fields"]["route"], "/api/v1/health/live");
    assert_eq!(line["fields"]["client_ip"], "192.0.2.7");
    assert_eq!(line["span"]["request_id"], answered.request_id.as_str());
    assert!(!log.text().contains("hunter2"));
}

#[test]
fn an_unmatched_path_and_an_invented_method_are_not_logged_as_sent() {
    // Built before capturing: opening a store logs too.
    let first = app().unwrap();
    let (log, _guard) = capture().unwrap();
    answer(first, request("HUNTER2", "/accounts/12345").unwrap()).unwrap();
    assert!(log.text().contains(r#""route":"unmatched""#));
    assert!(log.text().contains(r#""method":"OTHER""#));
    assert!(!log.text().contains("HUNTER2"));
    assert!(!log.text().contains("12345"));
}

fn answered_id(policy: RequestIdPolicy, sent: &str) -> Outcome<String> {
    let mut asked = request("GET", "/api/v1/health/live")?;
    asked.headers_mut().insert("x-request-id", sent.parse()?);
    let state = support::app_in(&support::directory()?, Registration::Closed)?;
    Ok(answer(router(policy, edge()?, state), asked)?.request_id)
}

#[test]
fn the_server_makes_its_own_request_id_unless_told_to_accept() {
    let sent = "0190f5a4-7b1c-7def-8a3b-1c2d3e4f5a6b";
    let generated = answered_id(RequestIdPolicy::Generate, sent).unwrap();
    assert_ne!(generated, sent);
    assert_eq!(answered_id(RequestIdPolicy::Accept, sent).unwrap(), sent);
}

#[test]
fn an_accepted_request_id_must_be_a_uuid() {
    let answered = answered_id(RequestIdPolicy::Accept, "not-a-uuid").unwrap();
    assert_eq!(answered.len(), 36);
}

#[test]
fn an_authenticated_request_logs_the_user_id_and_a_refusal_the_client_address() {
    let (server, cookie) = with_ana().unwrap();
    let (log, _guard) = capture().unwrap();
    server
        .with_cookie("GET /sessions/current", &cookie)
        .unwrap();
    server.sign_in(ANA, "not her password").unwrap();
    let text = log.text();
    assert!(text.contains(&format!(r#""user_id":"{ANA_ID}""#)), "{text}");
    assert!(text.contains(r#""message":"sign-in failed""#), "{text}");
    assert!(text.contains(r#""client_ip":"0.0.0.0""#), "{text}");
    assert!(!text.contains(ANA) && !text.contains("not her password"));
}

//! The session cookie (`docs/threat-model.md`, Sessions and cookies).

use axum::http::{HeaderMap, header};

use crate::domain::SessionToken;

const NAME: &str = "__Host-muninn_session";

const ATTRIBUTES: &str = "HttpOnly; Secure; SameSite=Lax; Path=/";

/// The `Set-Cookie` that gives the browser `token`.
pub(super) fn holding(token: &SessionToken) -> String {
    let age = SessionToken::LIFETIME_SECONDS;
    format!("{NAME}={}; {ATTRIBUTES}; Max-Age={age}", token.expose())
}

/// The `Set-Cookie` that makes the browser drop it.
pub(super) fn cleared() -> String {
    format!("{NAME}=; {ATTRIBUTES}; Max-Age=0")
}

fn session_of(pair: &str) -> Option<SessionToken> {
    let (name, value) = pair.trim().split_once('=')?;
    let ours = name == NAME && !value.is_empty();
    ours.then(|| SessionToken::new(value.to_owned()))
}

/// The token the request carries.
pub(super) fn token(headers: &HeaderMap) -> Option<SessionToken> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(session_of)
}

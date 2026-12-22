//! The behaviour of the use cases, over the in-memory fake.

use std::sync::atomic::Ordering;

use muninn_core::calendar::Instant;
use muninn_identity::adapters::memory::MemoryIdentity;
use muninn_identity::application::{Attempt, RegistrationMode, Users};
use muninn_identity::domain::{ClientKey, Locale, Proposal, Registered, SessionToken, SetupToken};

use super::support::{DAY, Outcome, PASSWORD, World, email, new_user, registration, run, world};

type Fake = World<MemoryIdentity>;

fn fake(mode: RegistrationMode) -> Outcome<Fake> {
    world(MemoryIdentity::default(), mode)
}

fn with_ana(mode: RegistrationMode) -> Outcome<Fake> {
    let fake = fake(mode)?;
    let registered = Registered::new(email("ana@example.org")?, Locale::English);
    run(fake.identity.create_user(registered))??;
    Ok(fake)
}

/// A signed-in fake: Ana registers with the setup token and signs in at instant 1000.
fn signed_in() -> Outcome<(Fake, SessionToken)> {
    let fake = fake(RegistrationMode::Closed)?;
    let setup = run(fake.identity.issue_setup_token())??;
    let request = registration("ana@example.org", setup)?;
    run(fake.identity.register(request))??;
    let token = token_for(&fake, "ana@example.org", PASSWORD)?;
    Ok((fake, token))
}

fn token_for(fake: &Fake, address: &str, password: &str) -> Outcome<SessionToken> {
    let proposal = Proposal::new(password.to_owned());
    let attempt = Attempt::new(address.to_owned(), proposal, ClientKey::new([1; 16]));
    let signed = run(fake.identity.sign_in(attempt))??;
    Ok(signed.token().clone())
}

fn set_time(fake: &Fake, millis: i64) {
    fake.clock.set(Instant::from_unix_millis(millis));
}

fn refused_as(outcome: Outcome<SessionToken>, message: &str) -> bool {
    outcome.is_err_and(|error| error.to_string() == message)
}

/// Whether the token names a live session.
fn is_live(fake: &Fake, token: &SessionToken) -> bool {
    run(fake.identity.current(token)).is_ok_and(|user| user.is_ok())
}

/// The email the token's session belongs to.
fn owner(fake: &Fake, token: &SessionToken) -> Outcome<String> {
    let live = run(fake.identity.current(token))??;
    Ok(live.user().registered().email().as_str().to_owned())
}

fn register(fake: &Fake, address: &str, token: Option<SetupToken>) -> Outcome<()> {
    let request = registration(address, token)?;
    run(fake.identity.register(request))??;
    Ok(())
}

fn refusal(fake: &Fake, address: &str, token: Option<SetupToken>) -> String {
    let refused = register(fake, address, token).err();
    refused.map_or_else(String::new, |error| error.to_string())
}

const NO_TOKEN: &str = "the setup token is missing or wrong";
const WRONG: &str = "the email and password do not match a user";

#[test]
fn the_first_registration_needs_the_setup_token_and_spends_it() {
    let fake = fake(RegistrationMode::Closed).unwrap();
    let setup = run(fake.identity.issue_setup_token()).unwrap().unwrap();
    for wrong in [None, Some(SetupToken::new("guess".to_owned()))] {
        assert_eq!(refusal(&fake, "ana@example.org", wrong), NO_TOKEN);
    }
    register(&fake, "ana@example.org", setup.clone()).unwrap();
    let again = refusal(&fake, "bia@example.org", setup);
    assert_eq!(again, "registration is closed");
    let spent = run(fake.identity.issue_setup_token()).unwrap().unwrap();
    assert!(spent.is_none());
}

#[test]
fn open_registration_still_guards_the_first_user() {
    let empty = fake(RegistrationMode::Open).unwrap();
    assert_eq!(refusal(&empty, "ana@example.org", None), NO_TOKEN);
    let open = with_ana(RegistrationMode::Open).unwrap();
    register(&open, "bia@example.org", None).unwrap();
}

#[test]
fn an_unknown_email_and_a_wrong_password_answer_alike_and_both_verify_a_hash() {
    let (fake, _) = signed_in().unwrap();
    let before = fake.verified.load(Ordering::SeqCst);
    let attempts = ["ana@example.org", "nobody@example.org", "not an email"];
    for address in attempts {
        let refused = token_for(&fake, address, "wrong password");
        assert!(refused_as(refused, WRONG), "{address}");
    }
    assert_eq!(
        fake.verified.load(Ordering::SeqCst),
        before + attempts.len()
    );
}

#[test]
fn every_sign_in_issues_a_new_token() {
    let (fake, first) = signed_in().unwrap();
    let second = token_for(&fake, " ANA@example.org", PASSWORD).unwrap();
    assert_ne!(second, first);
    assert!(is_live(&fake, &first));
}

#[test]
fn a_session_idle_for_14_days_is_refused_and_use_keeps_it_alive() {
    let (fake, token) = signed_in().unwrap();
    for (day, live) in [(13, true), (26, true), (40, false)] {
        set_time(&fake, 1_000 + day * DAY);
        assert_eq!(is_live(&fake, &token), live, "day {day}");
    }
}

#[test]
fn a_session_in_use_is_refused_90_days_after_sign_in() {
    let (fake, token) = signed_in().unwrap();
    for day in (10..90).step_by(10) {
        set_time(&fake, 1_000 + day * DAY);
        assert!(is_live(&fake, &token), "day {day}");
    }
    set_time(&fake, 1_000 + 90 * DAY);
    assert!(!is_live(&fake, &token));
}

/// Ana's session, and one of Bia, whom the operator created.
fn two_sessions() -> Outcome<(Fake, SessionToken, SessionToken)> {
    let (fake, ana) = signed_in()?;
    let registered = Registered::new(email("bia@example.org")?, Locale::PtBr);
    let password = run(fake.identity.create_user(registered))??;
    let bia = token_for(&fake, "bia@example.org", password.expose())?;
    Ok((fake, ana, bia))
}

#[test]
fn one_users_session_reads_and_ends_only_their_own() {
    let (fake, ana, bia) = two_sessions().unwrap();
    assert_eq!(owner(&fake, &bia).unwrap(), "bia@example.org");
    run(fake.identity.sign_out(&bia)).unwrap().unwrap();
    assert!(!is_live(&fake, &bia));
    assert_eq!(owner(&fake, &ana).unwrap(), "ana@example.org");
}

fn reset(fake: &Fake, address: &str) -> Outcome<String> {
    let email = email(address)?;
    let password = run(fake.identity.reset_password(&email))??;
    Ok(password.expose().to_owned())
}

#[test]
fn a_reset_replaces_the_password_and_ends_the_sessions() {
    let (fake, token) = signed_in().unwrap();
    let new = reset(&fake, "ana@example.org").unwrap();
    assert!(!is_live(&fake, &token));
    let old = token_for(&fake, "ana@example.org", PASSWORD);
    assert!(refused_as(old, WRONG));
    token_for(&fake, "ana@example.org", &new).unwrap();
    let unknown = reset(&fake, "zed@example.org").unwrap_err();
    assert_eq!(unknown.to_string(), "no user has this email");
}

#[test]
fn a_sign_in_replaces_a_weaker_hash() {
    let fake = fake(RegistrationMode::Closed).unwrap();
    let user = new_user("ana@example.org", &format!("old:{PASSWORD}")).unwrap();
    let repository = fake.identity.repository();
    run(repository.register(user.clone())).unwrap().unwrap();
    token_for(&fake, "ana@example.org", PASSWORD).unwrap();
    let stored = run(repository.password_of(user.user_id())).unwrap();
    let stored = stored.unwrap().unwrap();
    assert_eq!(stored.phc(), format!("new:{PASSWORD}"));
}

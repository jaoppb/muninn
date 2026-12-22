//! Rate limiting through the sign-in use case and the counters, with a manual clock.

use muninn_core::calendar::Instant;
use muninn_identity::adapters::memory::MemoryIdentity;
use muninn_identity::application::{Attempt, IdentityError, Keys, RegistrationMode, Throttle};
use muninn_identity::domain::{ClientKey, Locale, Proposal, Registered, TokenDigest, Wait};

use super::support::{Outcome, World, email, run, world};

const MINUTE: i64 = 60 * 1000;

type Fake = World<MemoryIdentity>;

/// A fake with Ana, whose password is the generated one returned.
fn with_ana() -> Outcome<(Fake, String)> {
    let fake = world(MemoryIdentity::default(), RegistrationMode::Closed)?;
    let registered = Registered::new(email("ana@example.org")?, Locale::English);
    let password = run(fake.identity.create_user(registered))??;
    Ok((fake, password.expose().to_owned()))
}

/// Who tries: the client's number and the email it submits.
#[derive(Debug, Clone, Copy)]
struct Who<'text> {
    from: u8,
    email: &'text str,
}

const fn trying(from: u8, email: &str) -> Who<'_> {
    Who { from, email }
}

/// Signs in: `None` when it works, else what refused.
fn attempt(fake: &Fake, who: Who<'_>, password: &str) -> Outcome<Option<IdentityError>> {
    let proposal = Proposal::new(password.to_owned());
    let client = ClientKey::new([who.from; 16]);
    let attempt = Attempt::new(who.email.to_owned(), proposal, client);
    Ok(run(fake.identity.sign_in(attempt))?.err())
}

/// The seconds a refused attempt is told to wait, if it was throttled.
fn throttled(fake: &Fake, who: Who<'_>, password: &str) -> Outcome<Option<u64>> {
    Ok(match attempt(fake, who, password)? {
        Some(IdentityError::Throttled(wait)) => Some(wait.seconds()),
        _ => None,
    })
}

fn wrong(fake: &Fake, who: Who<'_>) -> Outcome<()> {
    let refused = attempt(fake, who, "wrong password")?;
    let judged = matches!(refused, Some(IdentityError::InvalidCredentials));
    Ok(judged.then_some(()).ok_or_else(|| format!("{refused:?}"))?)
}

fn fail(fake: &Fake, who: Who<'_>, times: usize) -> Outcome<()> {
    std::iter::repeat_n(who, times).try_for_each(|who| wrong(fake, who))
}

fn after_minutes(fake: &Fake, minutes: i64) {
    let millis = minutes.saturating_mul(MINUTE).saturating_add(1_000);
    fake.clock.set(Instant::from_unix_millis(millis));
}

#[test]
fn a_slowed_email_is_refused_even_with_the_right_password_until_the_wait_ends() {
    let (fake, password) = with_ana().unwrap();
    fail(&fake, trying(1, "ana@example.org"), 5).unwrap();
    let wait = throttled(&fake, trying(2, " ANA@example.org "), &password).unwrap();
    assert_eq!(wait, Some(60));
    after_minutes(&fake, 1);
    let after = attempt(&fake, trying(2, "ana@example.org"), &password).unwrap();
    assert!(after.is_none(), "{after:?}");
}

#[test]
fn the_wait_doubles_and_never_passes_15_minutes() {
    let (fake, _) = with_ana().unwrap();
    fail(&fake, trying(1, "ana@example.org"), 4).unwrap();
    let mut now = 0;
    // A new address each time, so that only the email's limit is in play.
    for (round, minutes) in (2..).zip([1, 2, 4, 8, 15, 15]) {
        fail(&fake, trying(round, "ana@example.org"), 1).unwrap();
        let wait = throttled(&fake, trying(round, "ana@example.org"), "wrong password").unwrap();
        assert_eq!(wait, Some(minutes * 60));
        now = i64::try_from(minutes).unwrap().saturating_add(now);
        after_minutes(&fake, now);
    }
}

#[test]
fn an_email_nobody_has_is_throttled_like_any_other() {
    let (fake, _) = with_ana().unwrap();
    fail(&fake, trying(1, "nobody@example.org"), 5).unwrap();
    let wait = throttled(&fake, trying(1, "nobody@example.org"), "wrong password").unwrap();
    assert_eq!(wait, Some(60));
}

#[test]
fn a_successful_sign_in_clears_the_email_count() {
    let (fake, password) = with_ana().unwrap();
    fail(&fake, trying(1, "ana@example.org"), 4).unwrap();
    assert!(
        attempt(&fake, trying(1, "ana@example.org"), &password)
            .unwrap()
            .is_none()
    );
    fail(&fake, trying(1, "ana@example.org"), 4).unwrap();
}

#[test]
fn an_address_is_refused_after_10_failures_for_the_rest_of_the_window() {
    let (fake, password) = with_ana().unwrap();
    for number in 0..10 {
        fail(&fake, trying(1, &format!("{number}@example.org")), 1).unwrap();
    }
    let wait = throttled(&fake, trying(1, "ana@example.org"), &password).unwrap();
    assert_eq!(wait, Some(15 * 60));
    assert!(
        attempt(&fake, trying(2, "ana@example.org"), &password)
            .unwrap()
            .is_none()
    );
    after_minutes(&fake, 15);
    assert!(
        attempt(&fake, trying(1, "ana@example.org"), &password)
            .unwrap()
            .is_none()
    );
}

#[test]
fn successful_sign_ins_do_not_use_up_the_address_limit() {
    let (fake, password) = with_ana().unwrap();
    for _ in 0..12 {
        let refused = attempt(&fake, trying(1, "ana@example.org"), &password).unwrap();
        assert!(refused.is_none(), "{refused:?}");
    }
}

fn keys(client: u8, address: u8) -> Keys {
    Keys::new(
        ClientKey::new([client; 16]),
        TokenDigest::new([address; 32]),
    )
}

fn admit(throttle: &Throttle, keys: Keys, millis: i64) -> Result<(), Wait> {
    throttle.admit_sign_in(keys, Instant::from_unix_millis(millis))
}

#[test]
fn a_full_table_forgets_the_least_recently_used_key_that_is_not_waiting() {
    let throttle = Throttle::with_capacity(2);
    for step in 0..5 {
        admit(&throttle, keys(step, 1), i64::from(step)).unwrap();
    }
    // Email 1 is waiting; 2 and then 3 fill and overflow the other place.
    admit(&throttle, keys(10, 2), 10).unwrap();
    admit(&throttle, keys(11, 3), 11).unwrap();
    assert!(admit(&throttle, keys(12, 1), 12).is_err());
}

#[test]
fn registration_allows_5_attempts_per_address_per_hour() {
    let throttle = Throttle::default();
    let client = ClientKey::new([1; 16]);
    let admit = |millis| throttle.admit_registration(client, Instant::from_unix_millis(millis));
    for millis in 0..5 {
        admit(millis).unwrap();
    }
    assert_eq!(admit(5).map_err(Wait::seconds), Err(3600));
    admit(60 * MINUTE).unwrap();
}

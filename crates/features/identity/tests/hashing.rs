//! argon2id as the threat model sets it.

use std::future::Future;

use argon2::password_hash::phc::PasswordHash as Phc;
use argon2::{Argon2, PasswordHasher as _};
use muninn_identity::adapters::Argon2Hasher;
use muninn_identity::application::{Hasher as _, Pepper, Verdict};
use muninn_identity::domain::{Password, PasswordHash};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

const PASSWORD: &str = "correct horse battery";

struct Fixed([u8; 32]);

impl Pepper for Fixed {
    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

fn password(text: &str) -> Outcome<Password> {
    Ok(Password::submitted(text.to_owned()).ok_or("too long")?)
}

fn hashed(byte: u8) -> Outcome<PasswordHash> {
    let password = password(PASSWORD)?;
    Ok(run(hasher(byte).hash(password))??)
}

fn verdict(byte: u8, text: &str, hash: &PasswordHash) -> Outcome<Verdict> {
    let password = password(text)?;
    Ok(run(hasher(byte).verify(password, hash.clone()))??)
}

fn hasher(byte: u8) -> Argon2Hasher {
    Argon2Hasher::new(Fixed([byte; 32]))
}

#[test]
fn a_hash_records_the_parameters_and_a_salt_of_its_own() {
    let (first, second) = (hashed(1).unwrap(), hashed(1).unwrap());
    let recorded = "$argon2id$v=19$m=65536,t=3,p=1$";
    assert!(first.phc().starts_with(recorded), "{}", first.phc());
    let parsed = Phc::new(first.phc()).unwrap();
    assert_eq!(parsed.salt.unwrap().len(), 16);
    assert_ne!(first, second);
}

#[test]
fn a_hash_verifies_only_its_password_under_its_pepper() {
    let hash = hashed(1).unwrap();
    for (byte, text, expected) in [
        (1, PASSWORD, Verdict::Match),
        (1, "correct horse batterY", Verdict::Mismatch),
        (2, PASSWORD, Verdict::Mismatch),
    ] {
        assert_eq!(verdict(byte, text, &hash).unwrap(), expected, "{text}");
    }
}

/// A hash of the password under the same pepper with less memory and time.
fn weak() -> Outcome<PasswordHash> {
    let pepper = [1; 32];
    let params = argon2::Params::new(8 * 1024, 1, 1, None).map_err(|_| "params")?;
    let algorithm = argon2::Algorithm::Argon2id;
    let version = argon2::Version::V0x13;
    let argon2 = Argon2::new_with_secret(&pepper, algorithm, version, params);
    let argon2 = argon2.map_err(|_| "argon2")?;
    let hash = argon2.hash_password_with_salt(PASSWORD.as_bytes(), &[7; 16]);
    Ok(PasswordHash::new(hash.map_err(|_| "hash")?.to_string()))
}

#[test]
fn a_weaker_hash_is_outdated() {
    let hash = weak().unwrap();
    assert_eq!(verdict(1, PASSWORD, &hash).unwrap(), Verdict::Outdated);
}

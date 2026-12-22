//! The email and password rules.

use muninn_identity::domain::{Email, Password, Proposal, WeakPassword};

fn chosen(password: &str) -> Result<(), WeakPassword> {
    let parsed = Email::parse("ana.maria@example.org");
    let email = parsed.map_err(|_| WeakPassword::IsEmail)?;
    Password::chosen(Proposal::new(password.to_owned()), &email).map(drop)
}

#[test]
fn an_email_is_trimmed_and_lowercased() {
    let email = Email::parse("  Ana@Example.ORG ").unwrap();
    assert_eq!(email.as_str(), "ana@example.org");
}

#[test]
fn a_text_that_is_no_address_is_refused() {
    for text in [
        "",
        "ana",
        "@example.org",
        "ana@",
        "a@b@c",
        "a na@example.org",
    ] {
        assert!(Email::parse(text).is_err(), "{text}");
    }
}

#[test]
fn a_password_has_12_to_128_characters_and_no_composition_rules() {
    assert_eq!(chosen(&"a".repeat(11)), Err(WeakPassword::TooShort));
    assert_eq!(chosen(&"a".repeat(12)), Ok(()));
    assert_eq!(chosen(&"é".repeat(128)), Ok(()));
    assert_eq!(chosen(&"a".repeat(129)), Err(WeakPassword::TooLong));
}

#[test]
fn a_password_differs_from_the_email() {
    assert_eq!(chosen("Ana.Maria@example.org"), Err(WeakPassword::IsEmail));
}

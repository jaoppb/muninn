//! The email and password rules.

use muninn_identity::domain::{CsrfMask, CsrfToken, Email, Password, Proposal, WeakPassword};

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

#[test]
fn a_masked_csrf_token_is_the_mask_then_the_token_under_it() {
    let masked = CsrfToken::new([0x0f; 32]).masked(CsrfMask::new([0xff; 32]));
    assert_eq!(masked, format!("{}{}", "ff".repeat(32), "f0".repeat(32)));
    assert_eq!(
        CsrfToken::unmasked(&masked),
        Some(CsrfToken::new([0x0f; 32]))
    );
}

#[test]
fn a_text_that_is_no_masked_csrf_token_is_refused() {
    for text in [
        String::new(),
        "ab".repeat(32),
        "ab".repeat(63),
        "ab".repeat(65),
        "AB".repeat(64),
        "+a".repeat(64),
        "é".repeat(64),
    ] {
        assert_eq!(CsrfToken::unmasked(&text), None, "{text}");
    }
}

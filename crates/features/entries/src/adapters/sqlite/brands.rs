//! The brand logos of v0.1.0 by the names they answered to, for the upcaster of version 1
//! creation events. Frozen: a change would change the past (ADR 0016).

use muninn_core::icon::Icon;

use crate::domain::Name;

/// Each brand key and its names, already folded.
const BRANDS: [(&str, &[&str]); 9] = [
    ("brand-banco-do-brasil", &["banco do brasil", "bb"]),
    ("brand-bradesco", &["bradesco", "banco bradesco"]),
    ("brand-flash", &["flash"]),
    ("brand-icloud", &["icloud"]),
    ("brand-inter", &["inter", "banco inter"]),
    ("brand-itau", &["itau", "banco itau", "itau unibanco"]),
    ("brand-netflix", &["netflix"]),
    ("brand-nubank", &["nubank", "nu", "nu bank"]),
    ("brand-spotify", &["spotify"]),
];

/// The brand `name` answered to, if any.
pub(super) fn brand_of(name: &Name) -> Option<Icon> {
    let asked = name.key();
    let found = BRANDS
        .into_iter()
        .find(|(_, names)| names.contains(&asked.as_str()));
    found.and_then(|(key, _)| Icon::parse(key).ok())
}

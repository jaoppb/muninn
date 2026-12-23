//! The icon catalogue is the one of `docs/design/icons.md`.

use muninn_core::icon::Icon;

const NOTE: &str = include_str!("../../../docs/design/icons.md");

/// The first cell of every table row between the icon set and the model sections.
fn documented() -> Vec<&'static str> {
    let catalogue = NOTE.split("### `money`").nth(1).unwrap_or_default();
    let catalogue = catalogue.split("## 2.").next().unwrap_or_default();
    catalogue
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split('`').next())
        .collect()
}

#[test]
fn the_catalogue_holds_exactly_the_keys_of_the_design_note() {
    let keys: Vec<_> = Icon::KEYS.to_vec();
    assert_eq!(keys, documented());
}

#[test]
fn every_key_is_an_icon_that_gives_it_back() {
    for key in Icon::KEYS {
        assert_eq!(Icon::parse(key).map(Icon::key), Ok(key));
    }
}

#[test]
fn another_key_is_not_an_icon() {
    for refused in ["", "Bank", " bank", "landmark", "brand-nubank.svg"] {
        assert!(Icon::parse(refused).is_err(), "{refused:?}");
    }
}

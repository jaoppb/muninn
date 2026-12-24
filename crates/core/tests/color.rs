//! The closed palette of colors.

use muninn_core::color::{Color, UnknownColor};

#[test]
fn every_key_of_the_palette_parses_back_to_itself() {
    for key in Color::KEYS {
        assert_eq!(Color::parse(key).map(Color::key), Ok(key));
    }
}

#[test]
fn a_hex_value_or_an_unknown_name_is_refused() {
    for text in ["#fbdcd3", "gold", "Red", ""] {
        assert_eq!(Color::parse(text), Err(UnknownColor), "{text}");
    }
}

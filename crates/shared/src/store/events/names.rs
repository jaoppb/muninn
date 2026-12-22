//! Stream and event types sit unencrypted in the envelope forever, so only compile-time names of
//! the shape `<slice>.<name>` are stored.

/// A name that must not be stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    /// Not `<slice>.<aggregate>` in snake case.
    #[error("stream type `{0}` is not of the form `<slice>.<aggregate>` in snake case")]
    StreamType(&'static str),
    /// Not `<slice>.<EventName>` with the slice of its stream.
    #[error("event type `{0}` is not of the form `<slice>.<EventName>` with its stream's slice")]
    EventType(&'static str),
}

/// The slice of a well-formed stream type.
pub(super) fn slice_of(stream_type: &'static str) -> Result<&'static str, NameError> {
    let parts = stream_type.split_once('.');
    let valid = parts.filter(|(slice, name)| is_snake(slice) && is_snake(name));
    let slice = valid.map(|(slice, _)| slice);
    slice.ok_or(NameError::StreamType(stream_type))
}

/// Refuses an event type that is not `<slice>.<EventName>`.
pub(super) fn check_event_type(event_type: &'static str, slice: &str) -> Result<(), NameError> {
    let name = event_type
        .strip_prefix(slice)
        .and_then(|rest| rest.strip_prefix('.'));
    let valid = name.is_some_and(is_pascal);
    valid.then_some(()).ok_or(NameError::EventType(event_type))
}

fn is_snake(word: &str) -> bool {
    word.starts_with(|first: char| first.is_ascii_lowercase())
        && word
            .chars()
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_')
}

fn is_pascal(word: &str) -> bool {
    word.starts_with(|first: char| first.is_ascii_uppercase())
        && word.chars().all(|letter| letter.is_ascii_alphanumeric())
}

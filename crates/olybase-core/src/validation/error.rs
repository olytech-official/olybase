use std::ops::{Range};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
#[must_use]
pub enum ValidationError {
    /// Error for if MIN and MAX are reversed.
    /// This is not a problem with the input.
    #[error("min ({min}) is bigger than max ({max})")]
    InvalidBounds { min: usize, max: usize },

    /// The input has too few or too many characters.
    #[error("length must be between {min} and {max}, got {count}")]
    Length { min: usize, max: usize, count: usize },

    /// The input is empty
    #[error("Input is empty")]
    Empty,

    /// A grapheme holds more code points than allowed.
    #[error("Characters have too much padding")]
    BloatedLength,

    /// The input is larger than the byte limit.
    #[error("value is {bytes} bytes, maximum is {max_bytes}")]
    TooLarge { max_bytes: usize, bytes: usize },

    /// The input contains a character that is not allowed.
    #[error("invalid character {char} at index {index}")]
    InvalidChar { index: usize, char: char },

    /// The input contains a forbidden sequence.
    #[error("forbidden sequence {found:?} at byte {}..{}", index.start, index.end)]
    ForbiddenSequence { index: Range<usize>, found: String },

    #[error("{value:?} is reserved")]
    Reserved { value: String },

    /// The value contains no visible characters.
    #[error("value has no visible characters")]
    NoVisibleChars,
}
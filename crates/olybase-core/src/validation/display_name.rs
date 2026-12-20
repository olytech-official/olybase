use std::fmt::Display;
use std::ops::RangeInclusive;
use serde::{Deserialize, Serialize};
use crate::validation::check::{StrValidator, MAX_GRAPHEME_BYTES};
use crate::validation::error::ValidationError;
use crate::validation::normalize::StrUtils;
use crate::validation::username::Username;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DisplayName(String);

impl DisplayName {
    const LENGTH: RangeInclusive<usize> = 1..=32;
    const MAX_INPUT_BYTES: usize = 32 * MAX_GRAPHEME_BYTES * 2;
    const FORBIDDEN_CHARS: &[RangeInclusive<char>] = &[
        '\u{0000}'..='\u{001F}',
        '\u{007F}'..='\u{009F}',
        '\u{061C}'..='\u{061C}',
        '\u{200E}'..='\u{200F}',
        '\u{202A}'..='\u{202E}',
        '\u{2066}'..='\u{2069}',
    ];

    pub fn new(display_name: String) -> Result<Self, ValidationError> {
        let display_name = display_name.check_max_bytes(Self::MAX_INPUT_BYTES)?;
        let value = display_name
            .collapse_whitespace()
            .check_not_empty()?
            .check_length(Self::LENGTH)?
            .check_forbidden_chars(Self::FORBIDDEN_CHARS)?;
        Ok(Self(value))
    }

    #[must_use]
    pub fn from_trusted(username: String) -> Self {
        Self(username)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for DisplayName {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl Display for DisplayName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for DisplayName {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<DisplayName> for String {
    fn from(username: DisplayName) -> Self {
        username.0
    }
}
use std::fmt::Display;
use std::ops::RangeInclusive;
use crate::validation::check::StrValidator;
use crate::validation::error::ValidationError;
use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Username(String);

impl Username {
    const LENGTH: RangeInclusive<usize> = 3..=32;
    const MAX_INPUT_BYTES: usize = 32 * 4;
    const ALLOWED_CHARACTERS: &[RangeInclusive<char>] =
        &['a'..='z', '0'..='9', '_'..='_', '.'..='.'];
    const REJECTED_SEQUENCES: &[&str] = &[".."];
    const RESERVED_NAMES: &[&str] =
        &["admin", "root", "support", "system", "null"];

    pub fn new(username: String) -> Result<Self, ValidationError> {
        let mut value = username.check_max_bytes(Self::MAX_INPUT_BYTES)?;
        value.make_ascii_lowercase();
        let value = value
            .trim()
            .check_length(Self::LENGTH)?
            .check_chars(Self::ALLOWED_CHARACTERS)?
            .check_sequence(Self::REJECTED_SEQUENCES)?
            .check_reserved(Self::RESERVED_NAMES)?;
        Ok(Self(value.to_owned()))
    }

    /// Wraps a value that was validated earlier, Like a row loaded from the database.
    #[must_use]
    pub fn from_trusted(username: String) -> Self {
        Self(username)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Username {
    type Error = ValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl Display for Username {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Username {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<Username> for String {
    fn from(username: Username) -> Self {
        username.0
    }
}
use std::ops::RangeInclusive;
use unicode_segmentation::UnicodeSegmentation;
use crate::validation::error::ValidationError;

pub const MAX_GRAPHEME_BYTES: usize = 64;
pub const MAX_GRAPHEME_CHARS: usize = 5;

pub trait StrValidator: AsRef<str> + Sized {
    /// Rejects any character that isn't in the given allow list.
    ///
    /// example: 'a'..='z' only allows lowercase "a" to "z" and '_'..='_' only allows "_".
    fn check_chars(self, allowed: &[RangeInclusive<char>]) -> Result<Self, ValidationError>;
    /// Rejects any character inside the deny list. Counterpart of [`Self::check_chars`].
    fn check_forbidden_chars(
        self,
        forbidden: &[RangeInclusive<char>],
    ) -> Result<Self, ValidationError>;
    /// Rejects values that exactly equal a reserved string (case-sensitive, no normalization).
    fn check_reserved(self, reserved: &[&str]) -> Result<Self, ValidationError>;
    /// Rejects any forbidden value from inside a string.
    fn check_sequence(self, forbidden: &[&str]) -> Result<Self, ValidationError>;
    /// Rejects any values largen than X bytes
    fn check_max_bytes(self, max_bytes: usize) -> Result<Self, ValidationError>;
    /// Rejects values shorter than `range.start()` or longer than `range.end()`.
    fn check_length(self, range: RangeInclusive<usize>) -> Result<Self, ValidationError>;
    /// Rejects values that are empty or contain, whitespace or invisible characters.
    fn check_not_empty(self) -> Result<Self, ValidationError>;
}

impl<S: AsRef<str>> StrValidator for S {
    fn check_chars(self, allowed: &[RangeInclusive<char>]) -> Result<Self, ValidationError> {
        if let Some((index, char)) = self
            .as_ref()
            .char_indices()
            .find(|&(_, c)| !allowed.iter().any(|range| range.contains(&c)))
        {
            return Err(ValidationError::InvalidChar { index, char });
        }
        Ok(self)
    }

    fn check_forbidden_chars(
        self,
        forbidden: &[RangeInclusive<char>],
    ) -> Result<Self, ValidationError> {
        if let Some((index, char)) = self
            .as_ref()
            .char_indices()
            .find(|&(_, c)| forbidden.iter().any(|range| range.contains(&c)))
        {
            return Err(ValidationError::InvalidChar { index, char });
        }
        Ok(self)
    }

    fn check_reserved(self, reserved: &[&str]) -> Result<Self, ValidationError> {
        if reserved.contains(&self.as_ref()) {
            return Err(ValidationError::Reserved { value: self.as_ref().to_owned() });
        }
        Ok(self)
    }

    fn check_sequence(self, forbidden: &[&str]) -> Result<Self, ValidationError> {
        let hit = forbidden
            .iter()
            .filter(|pattern| !pattern.is_empty())
            .filter_map(|pattern| self.as_ref().find(pattern).map(|start| (start, *pattern)))
            .min_by_key(|&(start, _)| start);

        if let Some((start, pattern)) = hit {
            return Err(ValidationError::ForbiddenSequence {
                index: start..start + pattern.len(),
                found: pattern.to_owned(),
            });
        }
        Ok(self)
    }

    fn check_max_bytes(self, max_bytes: usize) -> Result<Self, ValidationError> {
        let bytes = self.as_ref().len();
        if bytes > max_bytes {
            return Err(ValidationError::TooLarge { max_bytes, bytes });
        }
        Ok(self)
    }

    fn check_length(self, range: RangeInclusive<usize>) -> Result<Self, ValidationError> {
        let (min, max) = (*range.start(), *range.end());
        if min > max {
            return Err(ValidationError::InvalidBounds { min, max });
        }

        let value = self.check_max_bytes(max.saturating_mul(MAX_GRAPHEME_BYTES))?;

        let mut count = 0;
        for grapheme in value.as_ref().graphemes(true).take(max.saturating_add(1)) {
            if !has_valid_grapheme_chars(grapheme) {
                return Err(ValidationError::BloatedLength);
            }
            count += 1;
        }
        if !range.contains(&count) {
            return Err(ValidationError::Length { min, max, count });
        }
        Ok(value)
    }

    fn check_not_empty(self) -> Result<Self, ValidationError> {
        if self.as_ref().is_empty() {
            return Err(ValidationError::Empty);
        }
        if self.as_ref().chars().all(is_invisible) {
            return Err(ValidationError::NoVisibleChars);
        }
        Ok(self)
    }
}

// Caps the max invisible characters so padding can be detected early.
// emojis get verified separately.
// One downside is that some special characters can be restricted too much.
fn has_valid_grapheme_chars(grapheme: &str) -> bool {
    emojis::get(grapheme).is_some() || grapheme.chars().count() <= MAX_GRAPHEME_CHARS
}

// A list of all invisible characters I could find.
fn is_invisible(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180B}'..='\u{180F}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF0}'..='\u{FFF8}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E0FFF}'
        )
}
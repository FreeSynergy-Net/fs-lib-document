//! The alternative text of a mention.
//!
//! Pattern: Value Object, checked once.

use fs_kernel_types::{BasicValue, TypeProblem};

/// Pattern: Value Object - what a reader reads who is not shown the target: one line, no line break, no U+FFFC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AltText(String);

impl AltText {
    /// The line as typed (trimmed, NFC: the rules of [`fs_kernel_types::Text`]).
    ///
    /// # Errors
    /// `Empty`, `Character`, `TooLong`.
    pub fn parse(typed: &str) -> Result<Self, TypeProblem> {
        if typed.contains('\u{FFFC}') {
            return Err(TypeProblem::Character);
        }
        fs_kernel_types::Text::parse(typed).map(|t| Self(t.canonical()))
    }

    /// The line.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

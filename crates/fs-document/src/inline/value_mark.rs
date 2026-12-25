//! The value mark: a date, a time stamp, a whole number or a duration typed INSIDE the text.
//!
//! Pattern: Value Object (the value of a unit mark, like the mention) over the basic values of `fs-kernel-types`. The marked range is the
//! AUTHOR's visible text; the typed value is stored in its canonical form, checked by the rules of its basic type. It names no record, so
//! it has no sight of its own: it is part of the text and has the text's marking. Drawing it never calls out (no rate, no map, no zone
//! lookup); any conversion is a person's explicit act.

use fs_kernel_types::{BasicValue, Date, DateTime, Duration, Integer, TypeProblem};
use serde::{Deserialize, Serialize};

/// Which basic type a value mark holds. A closed set: more types are added with their own rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ValueType {
    /// A calendar date.
    Date,
    /// A date with a time.
    DateTime,
    /// A whole number.
    Integer,
    /// A length of time.
    Duration,
}

impl ValueType {
    /// The word of this type in the stored form.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::DateTime => "datetime",
            Self::Integer => "integer",
            Self::Duration => "duration",
        }
    }

    /// The type of a stored word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Date, Self::DateTime, Self::Integer, Self::Duration]
            .into_iter()
            .find(|t| t.word() == word)
    }

    fn canonical(self, typed: &str) -> Result<String, TypeProblem> {
        match self {
            Self::Date => Date::parse(typed).map(|v| v.canonical()),
            Self::DateTime => DateTime::parse(typed).map(|v| v.canonical()),
            Self::Integer => Integer::parse(typed).map(|v| v.canonical()),
            Self::Duration => Duration::parse(typed).map(|v| v.canonical()),
        }
    }
}

/// What a value mark holds: its basic type and the value in its canonical text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ValueRaw", into = "ValueRaw")]
pub struct ValueMark {
    ty: ValueType,
    canonical: String,
}

/// The written form: every read runs the checks of the basic type.
#[derive(Serialize, Deserialize)]
struct ValueRaw {
    #[serde(rename = "type")]
    ty: ValueType,
    value: String,
}

impl TryFrom<ValueRaw> for ValueMark {
    type Error = TypeProblem;

    fn try_from(raw: ValueRaw) -> Result<Self, TypeProblem> {
        Self::new(raw.ty, &raw.value)
    }
}

impl From<ValueMark> for ValueRaw {
    fn from(v: ValueMark) -> Self {
        Self {
            ty: v.ty,
            value: v.canonical,
        }
    }
}

impl ValueMark {
    /// The value typed as `typed` of the type `ty`, checked and stored in its canonical form.
    ///
    /// # Errors
    /// The first rule of the basic type that `typed` breaks.
    pub fn new(ty: ValueType, typed: &str) -> Result<Self, TypeProblem> {
        Ok(Self {
            ty,
            canonical: ty.canonical(typed)?,
        })
    }

    /// The basic type.
    #[must_use]
    pub fn value_type(&self) -> ValueType {
        self.ty
    }

    /// The canonical text of the value.
    #[must_use]
    pub fn canonical(&self) -> &str {
        &self.canonical
    }
}

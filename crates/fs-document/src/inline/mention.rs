//! The mention: a kind of link whose target is a record, not a page.
//!
//! Pattern: Value Object (the value of a link-like mark) and Proxy for the name: the marked range is the AUTHOR's
//! alternative text (as with an image), the name is never stored and is asked of the owner for each reader
//! ([`MentionNames`]). Deviation from AS2 `Mention`: no `name`.

use crate::id::Uuid;
use fs_kernel_types::{CheckedName, RecordAddress, RelativeTo, TypeProblem, ValueKindName};
use serde::{Deserialize, Serialize};

/// Pattern: Value Object - whether the person marked this mention as the main one (an event's place). A closed set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rank {
    /// Not marked.
    #[default]
    Plain,
    /// Marked as the main one.
    Main,
}

/// Pattern: Value Object - what a mention points to. It holds no name and no alternative text (that is the range).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "MentionRaw", into = "MentionRaw")]
pub struct MentionValue {
    address: RecordAddress,
    kind: ValueKindName,
    relative_to: Option<RelativeTo>,
    rank: Rank,
}

/// The written form (in memory and clipboard only): every read runs the checks of the value.
#[derive(Serialize, Deserialize)]
struct MentionRaw {
    address: RecordAddress,
    kind: String,
    relative_to: Option<String>,
    main: bool,
}

impl TryFrom<MentionRaw> for MentionValue {
    type Error = TypeProblem;

    fn try_from(raw: MentionRaw) -> Result<Self, TypeProblem> {
        let rank = if raw.main { Rank::Main } else { Rank::Plain };
        Self::new(raw.address, ValueKindName::parse(&raw.kind)?)?
            .with_relative_to(raw.relative_to.as_deref().map(RelativeTo::from_text))
            .map(|v| v.with_rank(rank))
    }
}

impl From<MentionValue> for MentionRaw {
    fn from(value: MentionValue) -> Self {
        Self {
            address: value.address,
            kind: value.kind.as_str().to_owned(),
            relative_to: value.relative_to.map(|r| r.as_str().to_owned()),
            main: value.rank == Rank::Main,
        }
    }
}

impl MentionValue {
    /// A mention of the record at `address`, of the kind `kind` (`Location`, `Person`).
    ///
    /// # Errors
    /// `NotInList`: `kind` is a basic type; only a kind of record can be mentioned.
    pub fn new(address: RecordAddress, kind: ValueKindName) -> Result<Self, TypeProblem> {
        if kind.as_whole().is_none() {
            return Err(TypeProblem::NotInList);
        }
        Ok(Self {
            address,
            kind,
            relative_to: None,
            rank: Rank::Plain,
        })
    }

    /// With "starts here" or "ends here" (RFC 8984 `relativeTo`; `None` removes it).
    ///
    /// # Errors
    /// `Empty`, `Character`, `TooLong` for the word of an `Other`.
    pub fn with_relative_to(self, relative_to: Option<RelativeTo>) -> Result<Self, TypeProblem> {
        Ok(Self {
            relative_to: relative_to.map(RelativeTo::checked).transpose()?,
            ..self
        })
    }

    /// With this rank.
    #[must_use]
    pub fn with_rank(self, rank: Rank) -> Self {
        Self { rank, ..self }
    }

    /// The record pointed to.
    #[must_use]
    pub fn address(&self) -> &RecordAddress {
        &self.address
    }

    /// The kind of the record (routes the question for its name).
    #[must_use]
    pub fn kind(&self) -> &ValueKindName {
        &self.kind
    }

    /// Relative to the start or the end, if said.
    #[must_use]
    pub fn relative_to(&self) -> Option<&RelativeTo> {
        self.relative_to.as_ref()
    }

    /// Main or not.
    #[must_use]
    pub fn rank(&self) -> Rank {
        self.rank
    }
}

/// Pattern: Value Object (row of the read model) - one mention of a text: the mark, what it points to and the char
/// range of its alternative text. For the store's link table only, never for an export.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MentionRow {
    mark: Uuid,
    value: MentionValue,
    range: std::ops::Range<usize>,
}

impl MentionRow {
    pub(crate) fn new(mark: Uuid, value: MentionValue, range: std::ops::Range<usize>) -> Self {
        Self { mark, value, range }
    }

    /// The mention mark.
    #[must_use]
    pub fn mark(&self) -> Uuid {
        self.mark
    }

    /// What it points to.
    #[must_use]
    pub fn value(&self) -> &MentionValue {
        &self.value
    }

    /// Char offsets of the alternative text in its text (a block of a document).
    #[must_use]
    pub fn range(&self) -> std::ops::Range<usize> {
        self.range.clone()
    }
}

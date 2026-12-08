//! The mention: a kind of link whose target is a record, not a page.
//!
//! Pattern: Value Object (the value of a link-like mark) and Proxy for the name: the marked range is the AUTHOR's
//! alternative text (as with an image), the name is never stored and is asked of the owner for each reader
//! ([`MentionNames`]). Deviation from AS2 `Mention`: no `name`.

use crate::id::Uuid;
use fs_types::{RecordAddress, RelativeTo, TypeProblem, ValueKindName};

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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionValue {
    address: RecordAddress,
    kind: ValueKindName,
    relative_to: Option<RelativeTo>,
    rank: Rank,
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
    pub fn with_relative_to(self, _relative_to: Option<RelativeTo>) -> Result<Self, TypeProblem> {
        todo!("MT-1b: needs the word check of RelativeTo, which is private to fs-types today")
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

/// Pattern: Value Object (row of the read model) - one mention of an inline text: the mark, what it points to and the
/// char range of its alternative text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionRow {
    /// The mention mark.
    pub mark: Uuid,
    /// What it points to.
    pub value: MentionValue,
    /// Char offsets of the alternative text in the inline text.
    pub range: std::ops::Range<usize>,
}

/// Pattern: Strategy - what THIS reader is shown for a mention; used by every output (drawing, copy, export).
/// Hidden, unknown and no right are one answer (`None`), so they cannot be told apart.
pub trait MentionNames {
    /// The name of the target as this reader may see it; `None`: write the alternative text (or the shared word).
    fn shown(&self, mention: &MentionValue) -> Option<fs_types::Text>;
}

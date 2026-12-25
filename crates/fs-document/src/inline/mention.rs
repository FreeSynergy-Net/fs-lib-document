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

/// Pattern: Value Object - how a mention is shown: a small chip inside the text, or the target itself in place (an embed). A closed
/// set. Where the embed sits (alone in a paragraph = a block, inside text = inline at a capped size) follows from its position and is
/// stored nowhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Display {
    /// The label as a chip.
    #[default]
    Chip,
    /// The target shown in place (read only; only for a word its handler declares embeddable). The stored value keeps `Embed` even when
    /// the word later stops being embeddable or read only: the host that draws re-checks both at draw time and falls back to a chip.
    Embed,
}

/// Pattern: Value Object - what a mention points to. It holds no name and no alternative text (that is the range).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "MentionRaw", into = "MentionRaw")]
pub struct MentionValue {
    address: RecordAddress,
    kind: ValueKindName,
    role: Option<RelativeTo>,
    pinned: Option<u64>,
    display: Display,
    rank: Rank,
}

/// The written form (in memory and clipboard only): every read runs the checks of the value.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MentionRaw {
    address: RecordAddress,
    kind: String,
    role: Option<String>,
    #[serde(default)]
    pinned: Option<u64>,
    #[serde(default)]
    embed: bool,
    main: bool,
}

impl TryFrom<MentionRaw> for MentionValue {
    type Error = TypeProblem;

    fn try_from(raw: MentionRaw) -> Result<Self, TypeProblem> {
        let rank = if raw.main { Rank::Main } else { Rank::Plain };
        Self::new(raw.address, ValueKindName::parse(&raw.kind)?)?
            .with_role(raw.role.as_deref().map(RelativeTo::from_text))
            .map(|v| {
                v.with_rank(rank)
                    .with_pinned(raw.pinned)
                    .with_display(if raw.embed {
                        Display::Embed
                    } else {
                        Display::Chip
                    })
            })
    }
}

impl From<MentionValue> for MentionRaw {
    fn from(value: MentionValue) -> Self {
        Self {
            address: value.address,
            kind: value.kind.as_str().to_owned(),
            role: value.role.map(|r| r.as_str().to_owned()),
            pinned: value.pinned,
            embed: value.display == Display::Embed,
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
            role: None,
            pinned: None,
            display: Display::Chip,
            rank: Rank::Plain,
        })
    }

    /// With the role of the target in the sentence or the event: a word of the role list of the containing kind (`start` and `end`
    /// for an event, the RFC 8984 words; `None` removes it).
    ///
    /// # Errors
    /// `Empty`, `Character`, `TooLong` for the word of an `Other`.
    pub fn with_role(self, role: Option<RelativeTo>) -> Result<Self, TypeProblem> {
        Ok(Self {
            role: role.map(RelativeTo::checked).transpose()?,
            ..self
        })
    }

    /// With a pinned revision of the target (`None`: follow the latest). The reader of a pin still needs sight on the target today.
    #[must_use]
    pub fn with_pinned(self, pinned: Option<u64>) -> Self {
        Self { pinned, ..self }
    }

    /// Shown as a chip or as an embed.
    #[must_use]
    pub fn with_display(self, display: Display) -> Self {
        Self { display, ..self }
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

    /// The role of the target (`start`, `end`, ...), if said.
    #[must_use]
    pub fn role(&self) -> Option<&RelativeTo> {
        self.role.as_ref()
    }

    /// The pinned revision of the target, if the author pinned one.
    #[must_use]
    pub fn pinned(&self) -> Option<u64> {
        self.pinned
    }

    /// Chip or embed.
    #[must_use]
    pub fn display(&self) -> Display {
        self.display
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

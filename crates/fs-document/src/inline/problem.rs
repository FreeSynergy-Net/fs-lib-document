//! Why a text says no.
//!
//! Pattern: Value Object - the refusals of an inline text, each a value of its own.

/// Pattern: Value Object - why a text refuses something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum InlineProblem {
    /// A line break: more than one paragraph.
    #[error("inline text is one paragraph")]
    NotOneParagraph,
    /// A mark of a kind an inline text does not hold, or a kind and value that do not fit.
    #[error("this mark cannot stand here")]
    Mark,
    /// A mark outside the text, or a point of a kind that has none.
    #[error("mark range does not fit the text")]
    Range,
    /// Two mentions over the same text.
    #[error("mentions overlap")]
    Overlap,
    /// More than one main mention.
    #[error("more than one main mention")]
    TwoMains,
    /// A stored value of another shape.
    #[error("not the shape of an inline text")]
    Shape,
}

/// No mention mark has this id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("no such mention")]
pub struct NoSuchMention;

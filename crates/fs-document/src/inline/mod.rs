//! The inline text (one paragraph: text and marks) and the mention inside it.
//!
//! Pattern: Composite - the inline text is the base; a [`crate::Block`] is an inline text with attributes, a
//! [`crate::Document`] is blocks. A short field of another module holds one [`InlineText`], no document.

mod alt;
mod mention;
mod names;
mod text;
mod whole;
mod words;

pub use alt::AltText;
pub use mention::{MentionRow, MentionValue, Rank};
pub use names::{DrawnText, MentionNames, Named, NobodySees, Told, Word};
pub use text::{Inline, InlineProblem, InlineText, MarkId, NoSuchMention};

pub(crate) use names::draw;
pub(crate) use text::{edit, rows, whole_units};

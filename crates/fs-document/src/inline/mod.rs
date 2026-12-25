//! The inline text (one paragraph: text and marks) and the mention inside it.
//!
//! Pattern: Composite - the inline text is the base; a [`crate::Block`] is an inline text with attributes, a
//! [`crate::Document`] is blocks. A short field of another module holds one [`InlineText`], no document.

mod alt;
mod contract;
mod mention;
mod names;
mod problem;
mod rules;
mod text;
mod value_mark;
mod whole;
mod words;

pub use alt::AltText;
pub use contract::{Inline, MarkId};
pub use mention::{Display, MentionRow, MentionValue, Rank};
pub use names::{DrawnText, MentionNames, Named, NobodySees, Told, Word};
pub use problem::{InlineProblem, NoSuchMention};
pub use text::InlineText;
pub use value_mark::{ValueMark, ValueType};

pub(crate) use contract::rows;
pub(crate) use names::draw;
pub(crate) use rules::{edit, whole_units};

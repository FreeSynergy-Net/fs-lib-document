//! The inline text (one paragraph: text and marks) and the mention inside it.
//!
//! Pattern: Composite - the inline text is the base; a [`crate::Block`] is an inline text with attributes, a
//! [`crate::Document`] is blocks. A short field of another module holds one [`InlineText`], no document.

mod mention;
mod text;

pub use mention::{MentionNames, MentionRow, MentionValue, Rank};
pub use text::{Inline, InlineText, NotOneParagraph};

//! The base of everything that is text with marks.
//!
//! Pattern: Composite (leaf contract) with default methods - [`InlineText`] and [`crate::Block`] are both [`Inline`];
//! the edit rules live once, in the trait (MT-1b bodies move them there from `Block`, which then delegates).

use super::mention::MentionRow;
use crate::doc::Block;
use crate::id::Uuid;
use crate::mark::{Mark, MarkSet};
use crate::text::Text;
use serde::{Deserialize, Serialize};

/// Pattern: Composite (leaf contract) - a text with stand-off marks that stay consistent through edits.
pub trait Inline {
    /// The text.
    fn text(&self) -> &Text;

    /// The marks over the text.
    fn marks(&self) -> &MarkSet;

    /// Text and marks together, for the shared edit rules only.
    fn parts_mut(&mut self) -> (&mut Text, &mut MarkSet);

    /// Add a mark, clamped and snapped to grapheme boundaries (the rule of [`Block::add_mark`]).
    fn add_mark(&mut self, _mark: Mark) -> Uuid {
        todo!("MT-1b")
    }

    /// Replace the chars `start..end`; marks follow. The marks that died with their text are returned.
    fn replace(&mut self, _start: usize, _end: usize, _new: &str) -> Vec<Mark> {
        todo!("MT-1b")
    }

    /// The mentions in order, for the link table of whoever stores this text (names are not in a row).
    fn mention_rows(&self) -> Vec<MentionRow> {
        todo!("MT-1b: needs the mention mark")
    }
}

/// The text holds a line break: it is more than one paragraph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("inline text is one paragraph")]
pub struct NotOneParagraph;

/// Pattern: Value Object - one paragraph with its marks, held inline in a record. No blocks, no history, no id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InlineText {
    text: Text,
    marks: MarkSet,
}

impl InlineText {
    /// A paragraph without marks.
    ///
    /// # Errors
    /// [`NotOneParagraph`].
    pub fn new(_text: Text) -> Result<Self, NotOneParagraph> {
        todo!("MT-1b")
    }
}

impl Inline for InlineText {
    fn text(&self) -> &Text {
        &self.text
    }
    fn marks(&self) -> &MarkSet {
        &self.marks
    }
    fn parts_mut(&mut self) -> (&mut Text, &mut MarkSet) {
        (&mut self.text, &mut self.marks)
    }
}

impl Inline for Block {
    fn text(&self) -> &Text {
        &self.text
    }
    fn marks(&self) -> &MarkSet {
        &self.marks
    }
    fn parts_mut(&mut self) -> (&mut Text, &mut MarkSet) {
        (&mut self.text, &mut self.marks)
    }
}

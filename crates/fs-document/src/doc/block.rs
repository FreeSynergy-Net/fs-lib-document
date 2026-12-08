//! A block: text + marks + attributes, and the edits that keep them consistent.
//!
//! Pattern: Facade — `insert` / `splice` / `delete` move text and marks together so callers
//! cannot desynchronise them; the rules are those of the inline text (`crate::inline`).

use super::attrs::BlockAttrs;
use super::block_kind::BlockKind;
use crate::id::{new_id, Uuid};
use crate::inline::{draw, edit, snapped, whole_units, NobodySees};
use crate::mark::{Mark, MarkSet};
use crate::text::Text;
use serde::{Deserialize, Serialize};

/// One block of a document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Block {
    /// Identity.
    pub id: Uuid,
    /// Text.
    pub text: Text,
    /// Marks over the text.
    pub marks: MarkSet,
    /// Attributes.
    pub attrs: BlockAttrs,
}

impl Block {
    /// New block of `kind` holding `text`.
    #[must_use]
    pub fn new(kind: BlockKind, text: &str) -> Self {
        Self {
            id: new_id(),
            text: Text::new(text),
            marks: MarkSet::new(),
            attrs: BlockAttrs::new(kind),
        }
    }
    /// New paragraph.
    #[must_use]
    pub fn paragraph(text: &str) -> Self {
        Self::new(BlockKind::Paragraph, text)
    }

    /// The block as somebody reads it who is shown no mention target: alternative text or shared word in place, no
    /// mention mark and so no record address. For writers that have no names.
    #[must_use]
    pub fn for_nobody(&self) -> Self {
        let mut block = self.clone();
        draw(&mut block.text, &mut block.marks, &NobodySees);
        block
    }

    /// Add a mark, clamped to the text and snapped to grapheme-cluster boundaries (a range
    /// grows to whole clusters, a point moves to the nearest boundary), so nobody can mark
    /// half an emoji or a combined letter. Merge kinds merge as in [`MarkSet::add`], which also
    /// says what is not taken ([`crate::Inline::add_mark`] reports it).
    pub fn add_mark(&mut self, mark: Mark) -> Uuid {
        self.marks.add(snapped(&self.text, mark))
    }

    /// Insert text; marks move per their expand rules (the rules of [`crate::Inline::replace`]).
    pub fn insert(&mut self, at: usize, s: &str) {
        edit(&mut self.text, &mut self.marks, at, at, s);
    }

    /// Replace `start..end` by `new` **keeping** marks that cover the replaced text: they
    /// are stretched or shrunk to the new text (unlike delete + insert, where a mark that
    /// covers exactly the old text would die). Marks nested inside the replaced text
    /// collapse onto the new text; points inside move to the start. A mention touched inside
    /// goes as a whole, with the rest of its alternative text.
    pub fn splice(&mut self, start: usize, end: usize, new: &str) {
        let end = end.min(self.text.len());
        let (start, end) = whole_units(&self.marks, start.min(end), end);
        self.text.delete(start..end);
        self.text.insert(start, new);
        self.marks.on_splice(start, end, new.chars().count());
    }

    /// Delete a char range; marks whose whole text is gone are removed and returned.
    pub fn delete(&mut self, start: usize, end: usize) -> Vec<Mark> {
        edit(&mut self.text, &mut self.marks, start, end, "")
    }
}

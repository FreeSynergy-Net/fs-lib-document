//! The contract of everything that is text with marks.
//!
//! Pattern: Composite (leaf contract) with default methods - [`crate::InlineText`] and [`crate::Block`] are both
//! [`Inline`]; both use the one set of edit rules.

use super::alt::AltText;
use super::mention::MentionRow;
use super::names::{self, DrawnText, MentionNames};
use super::problem::{InlineProblem, NoSuchMention};
use super::rules::{edit, snapped};
use crate::doc::Block;
use crate::id::Uuid;
use crate::mark::{Mark, MarkSet};
use crate::text::Text;

/// The identity of a mark (the lib's operations take the same `Uuid`).
pub type MarkId = Uuid;

pub(super) mod sealed {
    use super::{InlineProblem, Mark, MarkSet, Text};

    /// The inside of an [`super::Inline`]: nobody outside reaches text and marks past the edit rules.
    pub trait Parts {
        fn text_ref(&self) -> &Text;
        fn marks_ref(&self) -> &MarkSet;
        fn parts_mut(&mut self) -> (&mut Text, &mut MarkSet);
        /// May this text be typed in?
        fn takes_text(&self, _new: &str) -> Result<(), InlineProblem> {
            Ok(())
        }
        /// May a mark of this kind stand here?
        fn takes_mark(&self, _mark: &Mark) -> Result<(), InlineProblem> {
            Ok(())
        }
    }
}

fn mention(marks: &MarkSet, id: MarkId) -> Result<Mark, NoSuchMention> {
    marks
        .get(id)
        .filter(|m| m.mention_value().is_some())
        .cloned()
        .ok_or(NoSuchMention)
}

/// Pattern: Composite (leaf contract) - a text with stand-off marks that stay consistent through edits. A mention is
/// one unit: typing never changes its alternative text, it is never split or shrunk, it dies only as a whole.
pub trait Inline: sealed::Parts {
    /// The text. For a reader use [`Inline::drawn`]: it holds the alternative texts, never the names.
    fn text(&self) -> &Text {
        self.text_ref()
    }

    /// The marks over the text.
    fn marks(&self) -> &MarkSet {
        self.marks_ref()
    }

    /// Add a mark, clamped to the text and snapped to grapheme-cluster boundaries (a range grows to whole clusters, a
    /// point moves to the nearest boundary), so nobody can mark half an emoji or a combined letter. Merge kinds merge
    /// as in [`MarkSet::add`].
    ///
    /// # Errors
    /// The mark cannot stand here, or it is a mention over another mention. Nothing changes then.
    fn add_mark(&mut self, mark: Mark) -> Result<MarkId, InlineProblem> {
        self.takes_mark(&mark)?;
        let (text, marks) = self.parts_mut();
        marks.add(snapped(text, mark))
    }

    /// Replace the chars `start..end`; marks follow. A mention touched in any part is removed as a whole, one without
    /// text only when it lies strictly inside. Returns the marks that died.
    ///
    /// # Errors
    /// The text may not be typed in here (a line break in an [`InlineText`]).
    fn replace(&mut self, start: usize, end: usize, new: &str) -> Result<Vec<Mark>, InlineProblem> {
        self.takes_text(new)?;
        let (text, marks) = self.parts_mut();
        Ok(edit(text, marks, start, end, new))
    }

    /// Set the alternative text of a mention (`None`: none, the mention stays as a point).
    ///
    /// # Errors
    /// [`NoSuchMention`].
    fn set_alt(&mut self, id: MarkId, alt: Option<AltText>) -> Result<(), NoSuchMention> {
        let (text, marks) = self.parts_mut();
        let mut own = mention(marks, id)?;
        let new = alt.as_ref().map_or("", AltText::as_str);
        let len = new.chars().count();
        marks.remove(id);
        text.delete(own.start..own.end);
        text.insert(own.start, new);
        marks.on_splice(own.start, own.end, len);
        own.end = own.start + len;
        // it stood here before the change: nothing to refuse
        marks.insert(own);
        Ok(())
    }

    /// Remove a mention together with its alternative text (one step); `None`: no such mention.
    fn remove_mention(&mut self, id: MarkId) -> Option<Mark> {
        let (text, marks) = self.parts_mut();
        let own = mention(marks, id).ok()?;
        marks.remove(id);
        if !own.is_point() {
            edit(text, marks, own.start, own.end, "");
        }
        Some(own)
    }

    /// Make this mention the main one; any other main one becomes plain.
    ///
    /// # Errors
    /// [`NoSuchMention`].
    fn make_main(&mut self, id: MarkId) -> Result<(), NoSuchMention> {
        let (_, marks) = self.parts_mut();
        mention(marks, id)?;
        marks.set_main(id);
        Ok(())
    }

    /// The mentions in order, for the link table of whoever stores this text (names are not in a row).
    fn mention_rows(&self) -> Vec<MentionRow> {
        rows(self.marks_ref())
    }

    /// The text as this reader reads it.
    fn drawn(&self, names: &dyn MentionNames) -> DrawnText {
        names::drawn(self.text_ref(), self.marks_ref(), names)
    }
}

pub(crate) fn rows(marks: &MarkSet) -> Vec<MentionRow> {
    marks
        .iter()
        .filter_map(|m| {
            let value = m.mention_value()?.clone();
            Some(MentionRow::new(m.id, value, m.start..m.end))
        })
        .collect()
}

impl sealed::Parts for Block {
    fn text_ref(&self) -> &Text {
        &self.text
    }
    fn marks_ref(&self) -> &MarkSet {
        &self.marks
    }
    fn parts_mut(&mut self) -> (&mut Text, &mut MarkSet) {
        (&mut self.text, &mut self.marks)
    }
}

impl Inline for Block {}

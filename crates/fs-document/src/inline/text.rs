//! The base of everything that is text with marks.
//!
//! Pattern: Composite (leaf contract) with default methods - [`InlineText`] and [`crate::Block`] are both [`Inline`];
//! the edit rules live once, here (`Block`'s own edit methods use them too).

use super::alt::AltText;
use super::mention::MentionRow;
use super::names::{self, DrawnText, MentionNames};
use crate::doc::Block;
use crate::id::Uuid;
use crate::mark::{Mark, MarkKind, MarkSet};
use crate::text::Text;
use serde::{Deserialize, Serialize};

/// The identity of a mark (the lib's operations take the same `Uuid`).
pub type MarkId = Uuid;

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

mod sealed {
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

/// Clamp a mark to the text and snap it to grapheme-cluster boundaries.
pub(crate) fn snapped(text: &Text, mut mark: Mark) -> Mark {
    let end = mark.end.min(text.len());
    let start = mark.start.min(end);
    (mark.start, mark.end) = text.snap_range(start, end);
    mark
}

/// The range an edit of `start..end` really takes: a mention touched in any part goes as a whole, and typing at a
/// place inside a mention lands after it (the alternative text is never typed into).
pub(crate) fn whole_units(marks: &MarkSet, start: usize, end: usize) -> (usize, usize) {
    let mut units = marks.iter().filter(|m| m.kind.is_unit());
    if start == end {
        return units
            .find(|m| m.start < start && start < m.end)
            .map_or((start, end), |m| (m.end, m.end));
    }
    units
        .filter(|m| m.start < end && start < m.end)
        .fold((start, end), |(s, e), m| (s.min(m.start), e.max(m.end)))
}

/// Replace `start..end` by `new`; returns the marks that died with their text.
pub(crate) fn edit(
    text: &mut Text,
    marks: &mut MarkSet,
    start: usize,
    end: usize,
    new: &str,
) -> Vec<Mark> {
    let end = end.min(text.len());
    let (start, end) = whole_units(marks, start.min(end), end);
    // a mention without text that stands at the start of the replaced range stays before the new text
    let stay: Vec<Uuid> = marks
        .iter()
        .filter(|m| m.kind.is_unit() && m.is_point() && m.start == start && start < end)
        .map(|m| m.id)
        .collect();
    text.delete(start..end);
    let dead = marks.on_delete(start, end);
    text.insert(start, new);
    marks.on_insert(start, new.chars().count());
    for id in stay {
        if let Some(m) = marks.get_mut(id) {
            (m.start, m.end) = (start, start);
        }
    }
    dead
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

    /// Add a mark, clamped and snapped to grapheme boundaries (the rule of [`Block::add_mark`]).
    ///
    /// # Errors
    /// The mark cannot stand here, or it is a mention over another mention.
    fn add_mark(&mut self, mark: Mark) -> Result<MarkId, InlineProblem> {
        self.takes_mark(&mark)?;
        if !mark.fits() {
            return Err(InlineProblem::Mark);
        }
        let (text, marks) = self.parts_mut();
        let mark = snapped(text, mark);
        if !marks.takes(&mark) {
            return Err(InlineProblem::Overlap);
        }
        Ok(marks.add(mark))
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
        marks.add(own);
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

/// A line break, the hard break of the model included.
fn breaks(text: &str) -> bool {
    text.contains([
        '\n', '\r', '\u{000B}', '\u{000C}', '\u{0085}', '\u{2028}', '\u{2029}',
    ])
}

/// The mark kinds an inline text holds: those its stored form can carry.
pub(super) fn held(kind: MarkKind) -> bool {
    matches!(
        kind,
        MarkKind::Strong
            | MarkKind::Emphasis
            | MarkKind::Code
            | MarkKind::Strike
            | MarkKind::Link
            | MarkKind::Mention
    )
}

/// Pattern: Value Object - one paragraph with its marks, held inline in a record. No blocks, no history, no id.
/// serde is the in-memory and clipboard form only, never the storage.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "InlineTextRaw")]
pub struct InlineText {
    text: Text,
    marks: MarkSet,
}

/// The read form, before the rules ran.
#[derive(Deserialize)]
struct InlineTextRaw {
    text: Text,
    marks: MarkSet,
}

impl TryFrom<InlineTextRaw> for InlineText {
    type Error = InlineProblem;

    fn try_from(raw: InlineTextRaw) -> Result<Self, InlineProblem> {
        Self::of(raw.text, raw.marks.as_slice().to_vec())
    }
}

impl InlineText {
    /// A paragraph without marks.
    ///
    /// # Errors
    /// [`InlineProblem::NotOneParagraph`].
    pub fn new(text: Text) -> Result<Self, InlineProblem> {
        Self::of(text, Vec::new())
    }

    /// The one check of every read path: nothing is repaired, a wrong value is refused.
    pub(super) fn of(text: Text, marks: Vec<Mark>) -> Result<Self, InlineProblem> {
        if breaks(&text.to_string()) {
            return Err(InlineProblem::NotOneParagraph);
        }
        for (i, m) in marks.iter().enumerate() {
            if !held(m.kind) || !m.fits() {
                return Err(InlineProblem::Mark);
            }
            if m.start > m.end
                || m.end > text.len()
                || (m.is_point() && !m.kind.behavior().allows_point())
            {
                return Err(InlineProblem::Range);
            }
            if marks[..i].iter().any(|o| o.collides(m)) {
                return Err(InlineProblem::Overlap);
            }
        }
        if marks.iter().filter(|m| m.is_main()).count() > 1 {
            return Err(InlineProblem::TwoMains);
        }
        Ok(Self {
            text,
            marks: MarkSet::from_vec(marks),
        })
    }
}

impl sealed::Parts for InlineText {
    fn text_ref(&self) -> &Text {
        &self.text
    }
    fn marks_ref(&self) -> &MarkSet {
        &self.marks
    }
    fn parts_mut(&mut self) -> (&mut Text, &mut MarkSet) {
        (&mut self.text, &mut self.marks)
    }
    fn takes_text(&self, new: &str) -> Result<(), InlineProblem> {
        if breaks(new) {
            return Err(InlineProblem::NotOneParagraph);
        }
        Ok(())
    }
    fn takes_mark(&self, mark: &Mark) -> Result<(), InlineProblem> {
        if held(mark.kind) {
            Ok(())
        } else {
            Err(InlineProblem::Mark)
        }
    }
}

impl Inline for InlineText {}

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

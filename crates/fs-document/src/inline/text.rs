//! One paragraph with its marks, as a value.
//!
//! Pattern: Value Object - checked on every way in; the edit rules come from [`Inline`].

use super::contract::{sealed, Inline};
use super::problem::InlineProblem;
use crate::mark::{Mark, MarkSet};
use crate::text::Text;
use serde::{Deserialize, Serialize};

/// A line break, the hard break of the model included.
fn breaks(text: &str) -> bool {
    text.contains([
        '\n', '\r', '\u{000B}', '\u{000C}', '\u{0085}', '\u{2028}', '\u{2029}',
    ])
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
            if !m.kind.spec().inline || !m.fits() {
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
        if mark.kind.spec().inline {
            Ok(())
        } else {
            Err(InlineProblem::Mark)
        }
    }
}

impl Inline for InlineText {}

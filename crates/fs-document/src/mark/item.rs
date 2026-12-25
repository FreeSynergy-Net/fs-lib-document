//! One mark and how it moves through edits.
//!
//! * `start == end`  -> **point**: something is *inserted* here (variable, footnote ref).
//! * `start <  end`  -> **range**: the text is *named* / *replaced* / formatted.
//!
//! Pattern: Strategy client — boundary decisions come from the mark's [`Expand`] rule, which
//! the kind's [`crate::MarkBehavior`] provides.

use super::behavior::Expand;
use super::kind::MarkKind;
use super::value::{LinkValue, MarkValue};
use crate::id::{new_id, Uuid};
use crate::inline::{MentionValue, Rank, ValueMark};
use serde::{Deserialize, Serialize};

/// A stand-off mark: lives next to the text, never inside it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "MarkRaw")]
pub struct Mark {
    /// Identity.
    pub id: Uuid,
    /// Meaning.
    pub kind: MarkKind,
    /// Payload.
    pub value: MarkValue,
    /// Char offsets into the block text. `start == end` = point.
    pub start: usize,
    /// End offset (exclusive).
    pub end: usize,
    /// Boundary behaviour (defaults to the kind's).
    pub expand: Expand,
}

/// A mark as read, before the pair of kind and value is checked.
#[derive(Deserialize)]
struct MarkRaw {
    id: Uuid,
    kind: MarkKind,
    value: MarkValue,
    start: usize,
    end: usize,
    expand: Expand,
}

impl TryFrom<MarkRaw> for Mark {
    type Error = &'static str;

    fn try_from(raw: MarkRaw) -> Result<Self, Self::Error> {
        let mark = Self {
            id: raw.id,
            kind: raw.kind,
            value: raw.value,
            start: raw.start,
            end: raw.end,
            expand: raw.expand,
        };
        mark.fits()
            .then_some(mark)
            .ok_or("mark kind and value do not belong together")
    }
}

impl Mark {
    /// A mention over its alternative text (`start == end`: none). The kind follows from the value.
    #[must_use]
    pub fn mention(start: usize, end: usize, value: MentionValue) -> Self {
        Self::new(MarkKind::Mention, start, end, MarkValue::Mention(value))
    }
    /// A typed value over its visible text.
    #[must_use]
    pub fn value(start: usize, end: usize, value: ValueMark) -> Self {
        Self::new(MarkKind::Value, start, end, MarkValue::Value(value))
    }
    /// What a value mark holds.
    #[must_use]
    pub fn value_mark(&self) -> Option<&ValueMark> {
        match &self.value {
            MarkValue::Value(v) => Some(v),
            _ => None,
        }
    }
    /// Do kind and value belong together? A mark that does not fit enters no [`crate::MarkSet`] and is not read.
    #[must_use]
    pub fn fits(&self) -> bool {
        (self.kind == MarkKind::Mention) == matches!(self.value, MarkValue::Mention(_))
            && (self.kind == MarkKind::Value) == matches!(self.value, MarkValue::Value(_))
    }
    /// What a mention mark points to.
    #[must_use]
    pub fn mention_value(&self) -> Option<&MentionValue> {
        match &self.value {
            MarkValue::Mention(v) => Some(v),
            _ => None,
        }
    }
    /// The main mention?
    pub(crate) fn is_main(&self) -> bool {
        self.mention_value().is_some_and(|v| v.rank() == Rank::Main)
    }
    pub(crate) fn set_rank(&mut self, rank: Rank) {
        if let MarkValue::Mention(v) = &mut self.value {
            *v = v.clone().with_rank(rank);
        }
    }
    /// Do two units claim the same text? Two points never do, nor does a point on a boundary.
    pub(crate) fn collides(&self, other: &Mark) -> bool {
        self.kind.is_unit()
            && other.kind.is_unit()
            && self.start < other.end
            && other.start < self.end
    }

    /// New range mark with the kind's default expansion.
    #[must_use]
    pub fn new(kind: MarkKind, start: usize, end: usize, value: MarkValue) -> Self {
        Self {
            id: new_id(),
            kind,
            value,
            start: start.min(end),
            end,
            expand: kind.behavior().expand(),
        }
    }
    /// New point mark.
    #[must_use]
    pub fn point(kind: MarkKind, at: usize, value: MarkValue) -> Self {
        Self::new(kind, at, at, value)
    }
    /// Is it a point?
    #[must_use]
    pub fn is_point(&self) -> bool {
        self.start == self.end
    }
    /// The link value, for link / image marks.
    #[must_use]
    pub fn link(&self) -> Option<&LinkValue> {
        match &self.value {
            MarkValue::Link(l) => Some(l),
            _ => None,
        }
    }

    /// Move through an insertion of `len` chars at `at`.
    pub fn on_insert(&mut self, at: usize, len: usize) {
        if self.is_point() {
            // A point stays put (typed text lands after it) iff expand contains `before`.
            if self.start > at || (self.start == at && !self.expand.before()) {
                self.start += len;
            }
            self.end = self.start;
            return;
        }
        if self.start > at || (self.start == at && !self.expand.before()) {
            self.start += len;
        }
        if self.end > at || (self.end == at && self.expand.after()) {
            self.end += len;
        }
    }

    /// Move through a deletion of `a..b`. Returns `false` if the mark died: its whole text
    /// (or the point's surrounding text) is gone and it takes the mark along (ADR 0042 §6).
    pub fn on_delete(&mut self, a: usize, b: usize) -> bool {
        if a >= b {
            return true;
        }
        if self.is_point() {
            if self.start > a && self.start < b {
                return false;
            }
        } else if self.start >= a && self.end <= b {
            return false;
        } else if self.kind.is_unit() && self.start < b && a < self.end {
            // a unit is never shrunk
            return false;
        }
        let m = |o: usize| {
            if o <= a {
                o
            } else if o >= b {
                o - (b - a)
            } else {
                a
            }
        };
        self.start = m(self.start);
        self.end = m(self.end);
        true
    }
}

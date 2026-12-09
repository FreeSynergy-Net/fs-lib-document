//! The edit rules of text with marks.
//!
//! Pattern: Pure Function - the one place that says how text and marks change together; no state of its own.

use crate::id::Uuid;
use crate::mark::{Mark, MarkSet};
use crate::text::Text;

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

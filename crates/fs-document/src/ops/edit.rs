//! Handler for [`crate::Op::Edit`].
//!
//! Pattern: Command handler — applies a text edit (exact offsets: replay, undo and import must reproduce text exactly; user edits snap via `Document::edit_op`) and builds its inverse from a snapshot of
//! the block's marks, so undo restores marks that died or were cut (wiki-ideas pitfall 8).

use super::error::ApplyError;
use super::op::Op;
use crate::doc::Document;
use crate::id::Uuid;
use crate::inline::{edit as inline_edit, whole_units};
use crate::mark::{Mark, MarkSet};

pub(super) fn apply(
    doc: &mut Document,
    block: Uuid,
    start: usize,
    end: usize,
    insert: &str,
    restore: Option<&[Mark]>,
) -> Result<Op, ApplyError> {
    let b = doc
        .block_mut(block)
        .ok_or(ApplyError::UnknownBlock(block))?;
    let len = b.text.len();
    if start > end || end > len {
        return Err(ApplyError::OutOfRange(start, end, len));
    }
    let before: Vec<Mark> = b.marks.as_slice().to_vec();
    // a new edit takes mentions as wholes; a snapshot (undo, redo) is replayed to the char
    let (start, end) = match restore {
        None => whole_units(&b.marks, start, end),
        Some(_) => (start, end),
    };
    let old = b.text.slice(start..end);
    if let Some(snapshot) = restore {
        b.text.delete(start..end);
        b.text.insert(start, insert);
        b.marks = MarkSet::from_vec(snapshot.to_vec());
    } else {
        inline_edit(&mut b.text, &mut b.marks, start, end, insert);
    }
    Ok(Op::Edit {
        block,
        start,
        end: start + insert.chars().count(),
        insert: old,
        restore: Some(before),
    })
}

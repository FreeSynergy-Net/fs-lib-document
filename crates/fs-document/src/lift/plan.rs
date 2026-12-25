//! The ops that turn the home block into the changed block: minimal, so what the work did not touch stays as it was.
//!
//! Pattern: Command producer — a text diff becomes `Edit`s (applied from the end, so earlier offsets stay valid), marks are compared
//! by id after the text edits, attributes are replaced only when they differ.

use crate::doc::{Block, BlockAttrs, Document};
use crate::external::diff_edits;
use crate::ops::Op;

fn same_attrs(a: &BlockAttrs, b: &BlockAttrs) -> bool {
    let (mut a, mut b) = (a.clone(), b.clone());
    a.source = None;
    b.source = None;
    a == b
}

/// The ops, in the order they must be applied to `home`, so that it becomes `target`.
pub(super) fn ops_for(home: &Block, target: &Block) -> Vec<Op> {
    let id = home.id;
    let old = home.text.slice(0..home.text.len());
    let new = target.text.slice(0..target.text.len());
    let mut ops: Vec<Op> = diff_edits(&old, &new)
        .into_iter()
        .rev()
        .map(|e| Op::Edit {
            block: id,
            start: e.start,
            end: e.end,
            insert: e.insert,
            restore: None,
        })
        .collect();
    // The marks of `home` after the text edits are the ones the normal edit rules leave; compare those with the target by id.
    let mut scratch = Document {
        id: crate::id::new_id(),
        blocks: vec![home.clone()],
    };
    for op in &ops {
        if scratch.apply(op).is_err() {
            break;
        }
    }
    let after = &scratch.blocks[0];
    for mark in &after.marks {
        if target.marks.get(mark.id) != Some(mark) {
            ops.push(Op::RemoveMark {
                block: id,
                mark: mark.id,
            });
        }
    }
    for mark in &target.marks {
        if after.marks.get(mark.id) != Some(mark) {
            ops.push(Op::AddMark {
                block: id,
                mark: mark.clone(),
            });
        }
    }
    if !same_attrs(&home.attrs, &target.attrs) {
        ops.push(Op::SetAttrs {
            block: id,
            attrs: target.attrs.clone(),
        });
    }
    ops
}

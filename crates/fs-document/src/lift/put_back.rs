//! The put-back: apply the change of a working copy to its home block, only when the block is still as it was lifted.
//!
//! Pattern: Optimistic concurrency (expect) over Command producer — a different fingerprint is a Conflict that names both versions;
//! nothing is applied. A failing op undoes the ops before it (every op returns its inverse), so the home block is never half changed.

use super::copy::{Lens, ReadOnly, WorkingCopy};
use super::fingerprint::{BlockFingerprint, Fingerprint};
use super::plan::ops_for;
use crate::doc::Document;
use crate::ops::{ApplyError, Op};

/// What a put-back did.
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    /// The ops that were applied to the home block (empty when the copy was not changed).
    pub ops: Vec<Op>,
    /// The fingerprint of the home block now.
    pub now: Fingerprint,
}

/// Why nothing was put back.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum PutBackError {
    /// The lens does not bring this block back exactly: the copy can be read but not put back.
    #[error("this copy is read-only: {0:?}")]
    ReadOnly(ReadOnly),
    /// The home block no longer exists (a removed block leaves a tombstone in the module that owns the document).
    #[error("the home block is gone")]
    Gone,
    /// The home block changed since the lift: both versions are named, nothing was applied.
    #[error("the home block changed since the lift")]
    Conflict {
        /// The version the copy was made from.
        expected: Fingerprint,
        /// The version the home block has now.
        found: Fingerprint,
    },
    /// An op did not fit the document; the earlier ops were undone.
    #[error(transparent)]
    Apply(#[from] ApplyError),
    /// An op did not fit AND an undo failed too: the home block may be half changed and must be read again before any new edit.
    #[error("an op failed ({first}) and the undo failed too ({undo}): the home block may be half changed")]
    UndoFailed {
        /// The op that failed.
        first: ApplyError,
        /// The first undo that failed.
        undo: ApplyError,
    },
}

/// Put the changed copy back into `doc` (the same document it was lifted from).
pub fn put_back(
    doc: &mut Document,
    copy: &WorkingCopy,
    lens: &dyn Lens,
    fingerprint: &dyn BlockFingerprint,
) -> Result<Applied, PutBackError> {
    if let Some(why) = copy.read_only {
        return Err(PutBackError::ReadOnly(why));
    }
    let home = doc.block(copy.ticket.block).ok_or(PutBackError::Gone)?;
    let found = fingerprint.of(home);
    if found != copy.ticket.expect {
        return Err(PutBackError::Conflict {
            expected: copy.ticket.expect.clone(),
            found,
        });
    }
    let ops = ops_for(home, &lens.lower(&copy.block));
    let mut undo: Vec<Op> = Vec::new();
    for op in &ops {
        match doc.apply(op) {
            Ok(inverse) => undo.push(inverse),
            Err(first) => {
                for inverse in undo.iter().rev() {
                    if let Err(undo) = doc.apply(inverse) {
                        return Err(PutBackError::UndoFailed { first, undo });
                    }
                }
                return Err(first.into());
            }
        }
    }
    let now = doc
        .block(copy.ticket.block)
        .map(|b| fingerprint.of(b))
        .ok_or(PutBackError::Gone)?;
    Ok(Applied { ops, now })
}

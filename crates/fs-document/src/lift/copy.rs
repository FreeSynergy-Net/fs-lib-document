//! The working copy and its ticket, and the lens between the home block and the copy.
//!
//! Pattern: Adapter (the lens) over Memento (the ticket). A lens that cannot bring a block back exactly makes the copy READ-ONLY for
//! that block: lift works, put-back is refused with a named reason.

use super::fingerprint::{BlockFingerprint, Fingerprint};
use crate::doc::{Block, Document};
use crate::id::Uuid;

/// Where a copy came from and which version it was made from: the put-back carries it as `expect`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    /// The home document, as its owner names it (opaque here).
    pub home: String,
    /// The home block.
    pub block: Uuid,
    /// The fingerprint of the home block when it was lifted.
    pub expect: Fingerprint,
}

/// Why a copy cannot be put back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOnly {
    /// The lens does not bring this block back exactly (it drops or changes something it does not model).
    LensLosesContent,
}

/// Turns a home block into a working copy and a changed copy back into a block of the home model.
pub trait Lens {
    /// The working copy of `home`.
    fn lift(&self, home: &Block) -> Block;
    /// The block of the home model that a (changed) working copy stands for.
    fn lower(&self, work: &Block) -> Block;
}

/// The lens of the block model itself: the copy is the block (exact by construction).
#[derive(Clone, Copy, Debug, Default)]
pub struct Identity;

impl Lens for Identity {
    fn lift(&self, home: &Block) -> Block {
        home.clone()
    }
    fn lower(&self, work: &Block) -> Block {
        work.clone()
    }
}

/// A block taken out of its document for work; only the lifting actor's session holds it (it is never stored, indexed or listed).
#[derive(Clone, Debug, PartialEq)]
pub struct WorkingCopy {
    /// The ticket for the put-back.
    pub ticket: Ticket,
    /// The block to change.
    pub block: Block,
    /// `Some` when the lens cannot bring this block back exactly.
    pub read_only: Option<ReadOnly>,
}

/// Lift the block `block` of `doc` (named `home` by its owner); `None` when the block does not exist.
pub fn lift(
    doc: &Document,
    home: &str,
    block: Uuid,
    lens: &dyn Lens,
    fingerprint: &dyn BlockFingerprint,
) -> Option<WorkingCopy> {
    let found = doc.block(block)?;
    let work = lens.lift(found);
    let exact = fingerprint.of(&lens.lower(&work)) == fingerprint.of(found);
    Some(WorkingCopy {
        ticket: Ticket {
            home: home.to_owned(),
            block,
            expect: fingerprint.of(found),
        },
        block: work,
        read_only: (!exact).then_some(ReadOnly::LensLosesContent),
    })
}

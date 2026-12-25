//! Lift and put back: work on ONE block as a working copy, then bring the change home.
//!
//! Pattern: Memento + Command producer — `lift` takes a copy of a block together with a TICKET (the block id and the fingerprint
//! it had), `put_back` turns the difference into ordinary [`crate::Op`]s on the home block, and only when the home block still has
//! the ticket's fingerprint (otherwise a Conflict, never a silent overwrite). The copy is no second truth: it is dropped when abandoned.

mod copy;
mod fingerprint;
mod plan;
mod put_back;

pub use copy::{lift, Identity, Lens, ReadOnly, Ticket, WorkingCopy};
pub use fingerprint::{BlockFingerprint, CanonicalJson, Fingerprint};
pub use put_back::{put_back, Applied, PutBackError};

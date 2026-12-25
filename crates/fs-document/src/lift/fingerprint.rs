//! The version of one block: a computed fingerprint of its content, never a stored counter.
//!
//! Pattern: Strategy — [`BlockFingerprint`] is the seam. The final strategy lowers a block to the parts of the one canonical-bytes digest
//! of the object contract (id, kind, text, attributes; each mark as the attribute `mark:<id>`, each own attribute as `attr:<name>`) and
//! calls it; until that digest exists, [`CanonicalJson`] compares the same parts as canonical text. The swap is one `impl`.

use crate::doc::Block;
use serde_json::{json, Value};

/// The version of a block as read at one moment (equal content gives an equal fingerprint, also after A to B to A).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Fingerprint(String);

impl Fingerprint {
    /// The canonical text (provisional form of the digest).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Computes the fingerprint of a block.
pub trait BlockFingerprint {
    /// The fingerprint of `block`: its id, kind, text, attributes and marks with their ids; NOT the source hint of an import.
    fn of(&self, block: &Block) -> Fingerprint;
}

/// The provisional strategy: the canonical JSON of the parts, keys sorted.
#[derive(Clone, Copy, Debug, Default)]
pub struct CanonicalJson;

impl BlockFingerprint for CanonicalJson {
    fn of(&self, block: &Block) -> Fingerprint {
        let mut attrs = block.attrs.clone();
        attrs.source = None;
        let mut marks: Vec<Value> = block
            .marks
            .iter()
            .map(|m| serde_json::to_value(m).unwrap_or(Value::Null))
            .collect();
        marks.sort_by_key(Value::to_string);
        let parts = json!({
            "id": block.id.to_string(),
            "text": block.text.slice(0..block.text.len()),
            "attrs": attrs,
            "marks": marks,
        });
        Fingerprint(parts.to_string())
    }
}

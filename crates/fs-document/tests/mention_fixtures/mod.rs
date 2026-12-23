//! The records and texts both mention test files start from.

use fs_lib_document::{Block, Document, Inline, InlineText, Mark, MentionValue, Text};
use fs_kernel_types::{CheckedName, RecordAddress, ValueKindName};

pub fn value(id: &str) -> MentionValue {
    let address = RecordAddress::parse(&format!(
        "freesynergy://local/net.example.place?id=urn:{id}"
    ))
    .unwrap();
    MentionValue::new(address, ValueKindName::parse("Location").unwrap()).unwrap()
}

/// `in HH, next door`, with a mention over `HH` (chars 3..5).
pub fn inline(id: &str) -> (InlineText, fs_lib_document::MarkId) {
    let mut t = InlineText::new(Text::new("in HH, next door")).unwrap();
    let mark = t.add_mark(Mark::mention(3, 5, value(id))).unwrap();
    (t, mark)
}

pub fn doc(id: &str, alt: &str) -> Document {
    let mut block = Block::paragraph(&format!("in {alt} today"));
    block
        .add_mark(Mark::mention(3, 3 + alt.chars().count(), value(id)))
        .unwrap();
    let mut doc = Document::new();
    doc.blocks.push(block);
    doc
}

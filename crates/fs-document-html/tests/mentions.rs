//! A mention without alternative text on a page: the shared hidden word, no address.

use fs_kernel_types::{CheckedName, RecordAddress, ValueKindName};
use fs_lib_document::{Block, Document, Inline, Mark, MentionValue};
use fs_lib_document_html::{HtmlExporter, HtmlExporterBuilder};

/// `in  today` with a mention without alternative text.
fn point(id: &str) -> Document {
    let address = RecordAddress::parse(&format!(
        "freesynergy://local/net.example.place?id=urn:{id}"
    ))
    .unwrap();
    let value = MentionValue::new(address, ValueKindName::parse("Location").unwrap()).unwrap();
    let mut block = Block::paragraph("in  today");
    block.add_mark(Mark::mention(3, 3, value)).unwrap();
    let mut doc = Document::new();
    doc.blocks.push(block);
    doc
}

#[test]
fn a_point_mention_shows_the_hidden_word_and_hides_which_target_it_is() {
    let page = HtmlExporter::default().render(&point("hidden")).body;
    assert!(page.contains("in hidden today"), "{page}");
    assert!(!page.contains("freesynergy"), "{page}");
    assert_eq!(page, HtmlExporter::default().render(&point("unknown")).body);
    let german = HtmlExporterBuilder::default().lang("de").build();
    let page = german.render(&point("hidden")).body;
    assert!(page.contains("in verborgen today"), "{page}");
}

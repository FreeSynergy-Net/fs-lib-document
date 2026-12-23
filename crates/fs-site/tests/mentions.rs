//! A built site shows the hidden word for a mention without alternative text.

mod common;
use common::{fixtures, opts, snapshot};
use fs_kernel_types::{CheckedName, RecordAddress, ValueKindName};
use fs_lib_document::{Block, Document, Inline, Mark, MentionValue};
use fs_lib_document_html::pass::PassError;
use fs_lib_document_site::{
    build, FileEntry, FolderSource, Listing, PageEntry, SiteConfig, SiteSource,
};
use std::io::Read;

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

/// The fixture site with every page text replaced by one point mention.
struct Mentioning(FolderSource, &'static str);

impl SiteSource for Mentioning {
    fn config(&self) -> &SiteConfig {
        self.0.config()
    }
    fn pages(&self) -> Listing<PageEntry> {
        let mut pages = self.0.pages();
        for p in &mut pages.items {
            p.document = point(self.1);
        }
        pages
    }
    fn media(&self) -> Listing<FileEntry> {
        self.0.media()
    }
    fn passthrough(&self) -> Listing<FileEntry> {
        self.0.passthrough()
    }
    fn open(&self, f: &FileEntry) -> Result<Box<dyn Read>, PassError> {
        self.0.open(f)
    }
}

#[test]
fn a_built_page_shows_the_hidden_word_and_hides_which_target_it_is() {
    let t = tempfile::tempdir().unwrap();
    let built = |id: &'static str| {
        let out = t.path().join(id);
        let source = FolderSource::open(fixtures().join("multi/landing")).unwrap();
        build(&Mentioning(source, id), &out, &opts()).unwrap();
        snapshot(&out)
    };
    let (hidden, unknown) = (built("hidden"), built("unknown"));
    let page = |name: &str| String::from_utf8(hidden[name].0.clone()).unwrap();
    assert!(page("en/index.html").contains("in hidden today"));
    assert!(page("de/index.html").contains("in verborgen today"));
    assert!(!page("en/index.html").contains("freesynergy://"));
    assert_eq!(hidden, unknown);
}

//! The test host of the flat form: a handler for the word `place.get` and a reader that sees one target.

#[path = "../mention_fixtures/mod.rs"]
#[allow(dead_code)]
mod mention_fixtures;

use fs_kernel_types::{BasicValue, CheckedName, Line, RelativeTo, ValueKindName};
use fs_lib_document::{
    FsCall, Handler, Handlers, Inline as _, MentionNames, MentionValue, Named, ReadMention, Told,
    Word,
};
use mention_fixtures::value;

/// A host that knows the word `place.get` (major 2; major 1 wrote the parameter `place` instead of `id`) and declares it embeddable.
pub struct Places {
    pub embeddable: bool,
}

impl Handler for Places {
    fn key(&self) -> &'static str {
        "place.get"
    }
    fn major(&self) -> u32 {
        2
    }
    fn embeddable(&self) -> bool {
        self.embeddable
    }
    fn read_only(&self) -> bool {
        true
    }
    fn handles(&self, m: &MentionValue) -> bool {
        m.kind().as_str() == "Location"
    }
    fn write(&self, m: &MentionValue) -> Option<Vec<(String, String)>> {
        let id = m.address().id().canonical();
        let mut params = vec![("id".to_owned(), id.clone())];
        if let Some(role) = m.role() {
            params.push(("role".to_owned(), role.as_str().to_owned()));
        }
        Some(params)
    }
    fn read(&self, call: &FsCall) -> Option<ReadMention> {
        if call.major.is_some_and(|m| m > self.major()) {
            return None; // a newer major than this handler knows: outdated, never a guess
        }
        let old_major = call.major.is_none_or(|m| m < self.major());
        let get = |n: &str| {
            call.params
                .iter()
                .find(|(k, _)| k == n)
                .map(|(_, v)| v.clone())
        };
        let id = get(if old_major { "place" } else { "id" })?;
        let mut v = value(id.trim_start_matches("urn:"));
        if let Some(r) = get("role") {
            v = v.with_role(Some(RelativeTo::from_text(&r))).ok()?;
        }
        Some(ReadMention {
            value: v,
            old_major,
        })
    }
}

pub fn places(embeddable: bool) -> Handlers {
    let mut h = Handlers::new();
    assert!(h.register(Box::new(Places { embeddable })));
    h
}

/// Sees `urn:shown`; everything else is hidden or unknown (one answer).
pub struct Reader;

impl MentionNames for Reader {
    fn told(&self, m: &MentionValue) -> Told {
        if m.address().id().canonical().as_str() == "urn:shown" {
            Told::Name(Named::new(fs_kernel_types::Text::parse("Hamburg").unwrap()))
        } else {
            Told::NotShown
        }
    }
    fn word(&self, kind: &ValueKindName, which: Word) -> Line {
        let line = |w| Line::plain(fs_kernel_types::Text::parse(w).unwrap());
        fs_lib_document::NobodySees::with(line("hidden"), line("deleted")).word(kind, which)
    }
}

pub fn doc_with(id: &str, role: Option<&str>, label: &str) -> fs_lib_document::Document {
    let mut v = value(id);
    if let Some(r) = role {
        v = v.with_role(Some(RelativeTo::from_text(r))).unwrap();
    }
    let mut b = fs_lib_document::Block::paragraph(&format!("fly from {label} today"));
    b.add_mark(fs_lib_document::Mark::mention(
        9,
        9 + label.chars().count(),
        v,
    ))
    .unwrap();
    let mut d = fs_lib_document::Document::new();
    d.blocks.push(b);
    d
}

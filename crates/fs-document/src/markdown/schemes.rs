//! The scheme form of a mention in Markdown: `[Hamburg](fs:place.get?id=<id>&role=start)` (see `FsCall`).
//!
//! Pattern: Strategy ([`SchemeTable`]) around the existing link machinery. The lib knows no kind and no address layout; a table of the host
//! says which kind word is a scheme and how an address and a target text turn into each other. On export a mention the exporting person
//! may see becomes an ordinary inline LINK (so the exporter's escaping of brackets applies); one it may not see, or that is gone, stays a
//! mention and is drawn as visible text only, never with its id. On import a link whose scheme the table knows becomes a mention; any
//! other scheme stays a plain link and nothing executes. Text is never parsed into a reference anywhere else.

use super::export::document::{export_drawn, for_export};
use super::export::ExportOptions;
use super::import::import_markdown;
use crate::doc::{Block, Document};
use crate::inline::{MentionNames, MentionValue, Told};
use crate::mark::{LinkStyle, LinkValue, Mark, MarkKind, MarkValue};

/// What a host knows about the schemes of its kinds.
pub trait SchemeTable {
    /// The target text of a mention (`place:<id>?role=from`), or `None` when its kind has no scheme.
    fn target_of(&self, mention: &MentionValue) -> Option<String>;
    /// The mention a target text stands for, or `None` for an unknown scheme or a target that does not read (it stays a plain link).
    fn mention_of(&self, target: &str) -> Option<MentionValue>;
}

/// The table of a host that has no scheme: the form is never written and never read.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSchemes;

impl SchemeTable for NoSchemes {
    fn target_of(&self, _: &MentionValue) -> Option<String> {
        None
    }
    fn mention_of(&self, _: &str) -> Option<MentionValue> {
        None
    }
}

/// Export for a reader with the scheme form of every mention that reader may see.
#[must_use]
pub fn export_with_schemes(
    doc: &Document,
    names: &dyn MentionNames,
    schemes: &dyn SchemeTable,
) -> String {
    let mut blocks = doc.blocks.clone();
    for b in &mut blocks {
        mentions_to_links(b, names, schemes);
    }
    export_drawn(&for_export(&blocks, names), ExportOptions::default()).0
}

/// Import Markdown; a link of a known scheme becomes a mention (the link text is its visible text).
#[must_use]
pub fn import_with_schemes(src: &str, schemes: &dyn SchemeTable) -> Document {
    let mut doc = import_markdown(src);
    for b in &mut doc.blocks {
        links_to_mentions(b, schemes);
    }
    doc
}

fn mentions_to_links(b: &mut Block, names: &dyn MentionNames, schemes: &dyn SchemeTable) {
    let convert: Vec<Mark> = b
        .marks
        .iter()
        .filter(|m| m.kind == MarkKind::Mention)
        .filter_map(|m| {
            let v = m.mention_value()?;
            if !matches!(names.told(v), Told::Name(_)) {
                return None; // hidden, gone or unknown: no id leaves, the exporter draws the words
            }
            let target = schemes.target_of(v)?;
            Some(Mark {
                kind: MarkKind::Link,
                value: MarkValue::Link(LinkValue::new(target, LinkStyle::Inline)),
                ..m.clone()
            })
        })
        .collect();
    for link in convert {
        b.marks.remove(link.id);
        if b.marks.add(link).is_ok() {
            b.attrs.source = None;
        }
    }
}

fn links_to_mentions(b: &mut Block, schemes: &dyn SchemeTable) {
    let convert: Vec<Mark> = b
        .marks
        .iter()
        .filter(|m| m.kind == MarkKind::Link)
        .filter_map(|m| {
            let l = m.link().filter(|l| l.style == LinkStyle::Inline)?;
            let v = schemes.mention_of(&l.path)?;
            Some(Mark {
                kind: MarkKind::Mention,
                value: MarkValue::Mention(v),
                ..m.clone()
            })
        })
        .collect();
    for mention in convert {
        b.marks.remove(mention.id);
        let _ = b.marks.add(mention);
    }
}

//! The flat form of a mention in Markdown: `[Hamburg](fs:place.get?id=<id>&role=start)`, and `![Hamburg](fs:...)` for an embed.
//!
//! Pattern: Facade over the existing link machinery and the [`Handlers`]. On export a mention the exporting person may see becomes an
//! ordinary inline LINK or, for an embed whose handler declares the word embeddable and read-only, an IMAGE (so the exporter's escaping
//! of brackets applies); one that person may not see (hidden, gone, unknown: one answer) stays a mention and is drawn as visible text
//! only, never with its id. The embedded content is never written, only the reference. On import a link or image whose key a handler
//! knows becomes a mention; any other scheme or key stays a plain link and nothing runs. Text is never parsed into a reference
//! anywhere else, and stored text is not rewritten by a read.

use super::export::document::{export_drawn, for_export};
use super::export::ExportOptions;
use super::fs_form::FsCall;
use super::handler::Handlers;
use super::import::import_markdown;
use crate::doc::{Block, Document};
use crate::inline::{Display, MentionNames, Told};
use crate::mark::{LinkStyle, LinkValue, Mark, MarkKind, MarkValue};

/// What an import found: how many calls were written for an older major (read in memory, counted) and how many could not be read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// Calls of an older major version of a known word.
    pub old_major: usize,
    /// Calls of a known word that did not read (a newer major, bad parameters): they stay plain links.
    pub unreadable: usize,
}

/// Export for a reader with the flat form of every mention that reader may see.
#[must_use]
pub fn export_with_handlers(
    doc: &Document,
    names: &dyn MentionNames,
    handlers: &Handlers,
) -> String {
    let mut blocks = doc.blocks.clone();
    for b in &mut blocks {
        mentions_to_marks(b, names, handlers);
    }
    export_drawn(&for_export(&blocks, names), ExportOptions::default()).0
}

/// Import Markdown; a link or image of a known key becomes a mention (its label is the visible text).
#[must_use]
pub fn import_with_handlers(src: &str, handlers: &Handlers) -> (Document, ImportReport) {
    let mut doc = import_markdown(src);
    let mut report = ImportReport::default();
    for b in &mut doc.blocks {
        marks_to_mentions(b, handlers, &mut report);
    }
    (doc, report)
}

/// Put `new` in the place of the mark `old_id`; when it is refused the old mark is put back (a mark is never lost).
fn replace(b: &mut Block, old_id: crate::id::Uuid, new: Mark) -> bool {
    let Some(old) = b.marks.remove(old_id) else {
        return false;
    };
    if b.marks.add(new).is_ok() {
        return true;
    }
    let _ = b.marks.add(old);
    false
}

fn mentions_to_marks(b: &mut Block, names: &dyn MentionNames, handlers: &Handlers) {
    let convert: Vec<Mark> = b
        .marks
        .iter()
        .filter(|m| m.kind == MarkKind::Mention)
        .filter_map(|m| {
            let v = m.mention_value()?;
            if !matches!(names.told(v), Told::Name(_)) {
                return None; // hidden, gone or unknown: no id leaves, the exporter draws the words
            }
            let h = handlers.for_mention(v)?;
            let embed = v.display() == Display::Embed && h.embeddable() && h.read_only();
            let call = FsCall {
                key: h.key().to_owned(),
                major: Some(h.major()),
                params: h.write(v)?,
            };
            Some(Mark {
                kind: if embed {
                    MarkKind::Image
                } else {
                    MarkKind::Link
                },
                value: MarkValue::Link(LinkValue::new(call.write()?, LinkStyle::Inline)),
                ..m.clone()
            })
        })
        .collect();
    for mark in convert {
        if replace(b, mark.id, mark) {
            b.attrs.source = None;
        }
    }
}

fn marks_to_mentions(b: &mut Block, handlers: &Handlers, report: &mut ImportReport) {
    let convert: Vec<Mark> = b
        .marks
        .iter()
        .filter(|m| matches!(m.kind, MarkKind::Link | MarkKind::Image))
        .filter_map(|m| {
            let l = m.link().filter(|l| l.style == LinkStyle::Inline)?;
            let call = FsCall::read(&l.path)?;
            let h = handlers.by_key(&call.key)?;
            // a newer major than the handler knows is outdated, never a guess: it stays a plain link
            if call.major.is_some_and(|major| major > h.major()) {
                report.unreadable += 1;
                return None;
            }
            let Some(read) = h.read(&call) else {
                report.unreadable += 1;
                return None;
            };
            // a call without a major, or of an older one, is read in memory and counted
            if call.major.is_none_or(|major| major < h.major()) {
                report.old_major += 1;
            }
            // an image of a word that is not declared embeddable and read-only is shown as a chip, never in place
            let embed = m.kind == MarkKind::Image && h.embeddable() && h.read_only();
            let value = read.with_display(if embed { Display::Embed } else { Display::Chip });
            Some(Mark {
                kind: MarkKind::Mention,
                value: MarkValue::Mention(value),
                ..m.clone()
            })
        })
        .collect();
    for mention in convert {
        replace(b, mention.id, mention);
    }
}

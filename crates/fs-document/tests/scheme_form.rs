//! The flat form `fs:place.get?id=<id>&role=start` in Markdown: written for who may see the target, read only for a key the host knows.

#[allow(dead_code)]
mod mention_fixtures;

use fs_kernel_types::{BasicValue, Line, RelativeTo, ValueKindName};
use fs_lib_document::{
    export_with_schemes, import_with_schemes, Block, Document, FsCall, Inline, Mark, MarkKind,
    MentionNames, MentionValue, Named, NoSchemes, SchemeTable, Told, Word,
};
use mention_fixtures::value;

/// A host that knows the key `place.get` with the parameters `id` and `role`.
struct Places;

impl SchemeTable for Places {
    fn target_of(&self, m: &MentionValue) -> Option<String> {
        let id = m.address().id().canonical();
        let mut params = vec![("id".to_owned(), id.clone())];
        if let Some(role) = m.role() {
            params.push(("role".to_owned(), role.as_str().to_owned()));
        }
        FsCall {
            key: "place.get".into(),
            params,
        }
        .write()
    }
    fn mention_of(&self, target: &str) -> Option<MentionValue> {
        let call = FsCall::read(target)?;
        if call.key != "place.get" {
            return None;
        }
        let get = |n: &str| {
            call.params
                .iter()
                .find(|(k, _)| k == n)
                .map(|(_, v)| v.clone())
        };
        let id = get("id")?;
        let mut v = value(id.trim_start_matches("urn:"));
        if let Some(r) = get("role") {
            v = v.with_role(Some(RelativeTo::from_text(&r))).ok()?;
        }
        Some(v)
    }
}

/// Sees `urn:shown`; everything else is hidden or unknown (one answer).
struct Reader;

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

fn doc_with(id: &str, role: Option<&str>, label: &str) -> Document {
    let mut v = value(id);
    if let Some(r) = role {
        v = v.with_role(Some(RelativeTo::from_text(r))).unwrap();
    }
    let mut b = Block::paragraph(&format!("fly from {label} today"));
    b.add_mark(Mark::mention(9, 9 + label.chars().count(), v))
        .unwrap();
    let mut d = Document::new();
    d.blocks.push(b);
    d
}

#[test]
fn a_visible_mention_is_written_as_the_one_scheme_form_and_reads_back_equal() {
    let doc = doc_with("shown", Some("start"), "Hamburg");
    let text = export_with_schemes(&doc, &Reader, &Places);
    assert!(
        text.contains("[Hamburg](fs:place.get?id=urn%3Ashown&role=start)"),
        "{text}"
    );
    let back = import_with_schemes(&text, &Places);
    let m = back.blocks[0]
        .marks
        .iter()
        .find(|m| m.kind == MarkKind::Mention)
        .expect("a mention");
    let v = m.mention_value().unwrap();
    assert_eq!(v.role().map(RelativeTo::as_str), Some("start"));
    assert_eq!(
        v.address(),
        doc.blocks[0]
            .marks
            .iter()
            .next()
            .unwrap()
            .mention_value()
            .unwrap()
            .address()
    );
    assert_eq!(
        back.blocks[0].text.to_string(),
        doc.blocks[0].text.to_string()
    );
}

#[test]
fn a_target_the_exporting_person_may_not_see_leaves_as_visible_text_without_its_id() {
    for id in ["hidden", "unknown"] {
        let text = export_with_schemes(&doc_with(id, None, "Somewhere"), &Reader, &Places);
        assert!(!text.contains("fs:") && !text.contains(id), "{text}");
    }
}

#[test]
fn an_unknown_scheme_or_an_unknown_key_stays_a_plain_link_and_nothing_runs() {
    let src = "see [a](evil:run?x=1) and [b](fs:unknown.cmd?id=1) and [c](fs:place.get?id=%ZZ) and [d](file:///etc/passwd)\n";
    let doc = import_with_schemes(src, &Places);
    assert!(doc.blocks[0].marks.iter().all(|m| m.kind == MarkKind::Link));
    assert_eq!(doc.blocks[0].marks.len(), 4);
}

#[test]
fn without_a_table_nothing_is_written_or_read_as_a_reference() {
    let text = export_with_schemes(&doc_with("shown", None, "Hamburg"), &Reader, &NoSchemes);
    assert!(!text.contains("fs:"));
    let doc = import_with_schemes("[Hamburg](fs:place.get?id=urn%3Ashown)\n", &NoSchemes);
    assert!(doc.blocks[0].marks.iter().all(|m| m.kind == MarkKind::Link));
}

#[test]
fn brackets_in_the_label_are_escaped_and_read_back() {
    let label = "A [B] C";
    let doc = doc_with("shown", None, label);
    let text = export_with_schemes(&doc, &Reader, &Places);
    let back = import_with_schemes(&text, &Places);
    assert_eq!(
        back.blocks[0].text.to_string(),
        doc.blocks[0].text.to_string()
    );
    assert_eq!(
        back.blocks[0]
            .marks
            .iter()
            .filter(|m| m.kind == MarkKind::Mention)
            .count(),
        1
    );
}

#[test]
fn the_flat_form_reads_only_its_shape() {
    let call = FsCall {
        key: "place.get".into(),
        params: vec![("id".into(), "a b&c=d(e)".into())],
    };
    let text = call.write().unwrap();
    // one parameter: no `&` separator, and the space, the parentheses, `&` and `=` of the value are percent-encoded
    assert!(!text.contains([' ', '(', ')', '&']), "{text}");
    assert_eq!(text.matches('=').count(), 1, "{text}");
    assert_eq!(FsCall::read(&text), Some(call));
    assert_eq!(FsCall::read("fs:Bad Key"), None);
    assert_eq!(FsCall::read("fs:a..b"), None);
    assert_eq!(FsCall::read("mailto:x@y"), None);
}

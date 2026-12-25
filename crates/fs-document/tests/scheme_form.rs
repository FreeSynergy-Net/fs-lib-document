//! The flat form `fs:place.get?id=<id>&role=start` in Markdown: written for who may see the target, read only for a key the host knows.

mod scheme_hosts;

use fs_kernel_types::RelativeTo;
use fs_lib_document::{export_with_handlers, import_with_handlers, FsCall, Handlers, MarkKind};
use scheme_hosts::{doc_with, places, Reader};

#[test]
fn a_visible_mention_is_written_as_the_one_scheme_form_and_reads_back_equal() {
    let doc = doc_with("shown", Some("start"), "Hamburg");
    let text = export_with_handlers(&doc, &Reader, &places(false));
    assert!(
        text.contains("[Hamburg](fs:place.get@2?id=urn%3Ashown&role=start)"),
        "{text}"
    );
    let back = import_with_handlers(&text, &places(false)).0;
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
        let text = export_with_handlers(&doc_with(id, None, "Somewhere"), &Reader, &places(true));
        assert!(!text.contains("fs:") && !text.contains(id), "{text}");
    }
}

#[test]
fn an_unknown_scheme_or_an_unknown_key_stays_a_plain_link_and_nothing_runs() {
    let src = "see [a](evil:run?x=1) and [b](fs:unknown.cmd?id=1) and [c](fs:place.get?id=%ZZ) and [d](file:///etc/passwd)\n";
    let doc = import_with_handlers(src, &places(false)).0;
    assert!(doc.blocks[0].marks.iter().all(|m| m.kind == MarkKind::Link));
    assert_eq!(doc.blocks[0].marks.len(), 4);
}

#[test]
fn without_a_table_nothing_is_written_or_read_as_a_reference() {
    let text = export_with_handlers(
        &doc_with("shown", None, "Hamburg"),
        &Reader,
        &Handlers::new(),
    );
    assert!(!text.contains("fs:"));
    let doc = import_with_handlers("[Hamburg](fs:place.get?id=urn%3Ashown)\n", &Handlers::new()).0;
    assert!(doc.blocks[0].marks.iter().all(|m| m.kind == MarkKind::Link));
}

#[test]
fn brackets_in_the_label_are_escaped_and_read_back() {
    let label = "A [B] C";
    let doc = doc_with("shown", None, label);
    let text = export_with_handlers(&doc, &Reader, &places(false));
    let back = import_with_handlers(&text, &places(false)).0;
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
        major: None,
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

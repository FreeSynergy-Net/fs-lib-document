//! The value mark: a typed value inside the text, stored canonical, never made from text that only looks like one.

use fs_lib_document::{
    export_markdown, import_markdown, Block, BlockFingerprint, CanonicalJson, Document,
    ExportOptions, Inline, InlineText, Mark, MarkKind, MarkSet, MarkValue, Text, ValueMark,
    ValueType,
};

fn date(text: &str) -> ValueMark {
    ValueMark::new(ValueType::Date, text).unwrap()
}

#[test]
fn a_date_is_stored_canonical_and_reads_back_as_a_typed_value() {
    let v = date("2026-12-25");
    assert_eq!(
        (v.value_type(), v.canonical()),
        (ValueType::Date, "2026-12-25")
    );
    let mut t = InlineText::new(Text::new("meet on Christmas Day")).unwrap();
    t.add_mark(Mark::value(8, 21, v.clone())).unwrap();
    let back = InlineText::from_whole(&t.to_whole()).unwrap();
    assert_eq!(back.to_whole(), t.to_whole());
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(serde_json::from_str::<ValueMark>(&json).unwrap(), v);
}

#[test]
fn a_value_that_breaks_the_rules_of_its_type_is_refused_also_when_read() {
    assert!(ValueMark::new(ValueType::Date, "not a date").is_err());
    assert!(ValueMark::new(ValueType::Integer, "12x").is_err());
    let bad = r#"{"type":"date","value":"2026-13-45"}"#;
    assert!(serde_json::from_str::<ValueMark>(bad).is_err());
}

#[test]
fn a_kind_and_a_value_of_another_kind_do_not_belong_together() {
    let mut m = Mark::value(0, 3, date("2026-12-25"));
    m.kind = MarkKind::Mention;
    assert!(!m.fits());
    let mut m = Mark::new(MarkKind::Value, 0, 3, MarkValue::None);
    assert!(!m.fits());
    m.value = MarkValue::Value(date("2026-12-25"));
    assert!(m.fits());
}

#[test]
fn text_that_only_looks_like_a_date_is_never_turned_into_a_mark_on_read() {
    let doc = import_markdown("Open on 2026-12-25 and 25.12.2026, amount 12 EUR.\n");
    assert!(doc.blocks.iter().all(|b| b.marks.is_empty()));
}

#[test]
fn a_value_mark_is_written_as_its_visible_text_and_changes_the_fingerprint() {
    let mut b = Block::paragraph("meet on Christmas Day");
    let plain = CanonicalJson.of(&b);
    b.marks.add(Mark::value(8, 21, date("2026-12-25"))).unwrap();
    let with = CanonicalJson.of(&b);
    assert_ne!(plain, with);
    let mut other = b.clone();
    other.marks = MarkSet::new();
    other
        .marks
        .add(Mark::value(8, 21, date("2026-12-26")))
        .unwrap();
    assert_ne!(with, CanonicalJson.of(&other));
    let mut d = Document::new();
    d.blocks.push(b);
    assert_eq!(
        export_markdown(&d, ExportOptions::default()).trim(),
        "meet on Christmas Day"
    );
}

//! The mention gains a role (replacing `relative_to`) and an optional pinned revision; old stored values read as before.

#[allow(dead_code)]
mod mention_fixtures;

use fs_kernel_types::RelativeTo;
use fs_lib_document::{Inline, InlineText, Mark, MentionValue, Text};
use mention_fixtures::value;

fn role(word: &str) -> RelativeTo {
    RelativeTo::from_text(word)
}

#[test]
fn a_mention_with_a_role_and_a_pin_stores_and_reads_back_equal() {
    let v = value("shown")
        .with_role(Some(role("start")))
        .unwrap()
        .with_pinned(Some(7));
    assert_eq!(v.role().map(RelativeTo::as_str), Some("start"));
    assert_eq!(v.pinned(), Some(7));
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(serde_json::from_str::<MentionValue>(&json).unwrap(), v);
    // as the whole value of a text: the mark carries role and pin
    let mut t = InlineText::new(Text::new("from HH today")).unwrap();
    t.add_mark(Mark::mention(5, 7, v)).unwrap();
    let back = InlineText::from_whole(&t.to_whole()).unwrap();
    assert_eq!(back.to_whole(), t.to_whole());
}

#[test]
fn a_value_without_a_role_or_a_pin_reads_as_before() {
    let v = value("shown");
    assert_eq!((v.role(), v.pinned()), (None, None));
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(serde_json::from_str::<MentionValue>(&json).unwrap(), v);
}

#[test]
fn an_old_stored_value_with_relative_to_reads_as_the_role() {
    let v = value("shown").with_role(Some(role("start"))).unwrap();
    let old = serde_json::to_string(&v)
        .unwrap()
        .replace("\"role\"", "\"relative_to\"");
    assert!(old.contains("relative_to"));
    let read: MentionValue = serde_json::from_str(&old).unwrap();
    assert_eq!(read.role().map(RelativeTo::as_str), Some("start"));
    // and it is written under the new name only
    assert!(!serde_json::to_string(&read)
        .unwrap()
        .contains("relative_to"));
}

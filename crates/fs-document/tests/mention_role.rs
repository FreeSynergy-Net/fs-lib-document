//! The mention gains a role (replacing `relative_to`) and an optional pinned revision; old stored values read as before.

#[allow(dead_code)]
mod mention_fixtures;

use fs_kernel_types::RelativeTo;
use fs_lib_document::{Display, Inline, InlineText, Mark, MentionValue, Text};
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
fn the_old_name_is_refused_by_the_in_memory_form_and_an_unknown_key_is_never_dropped_silently() {
    let v = value("shown").with_role(Some(role("start"))).unwrap();
    let json = serde_json::to_string(&v).unwrap();
    assert!(!json.contains("relative_to"));
    // the in-memory and clipboard form never held the old name as stored data; an unknown key is a read error, not a silent loss
    let old = json.replace("\"role\"", "\"relative_to\"");
    assert!(serde_json::from_str::<MentionValue>(&old).is_err());
    let extra = json.replacen('{', "{\"surprise\":1,", 1);
    assert!(serde_json::from_str::<MentionValue>(&extra).is_err());
}

#[test]
fn a_mention_shown_as_an_embed_stores_and_reads_back() {
    let v = value("shown").with_display(Display::Embed);
    assert_eq!(v.display(), Display::Embed);
    assert_eq!(value("shown").display(), Display::Chip);
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(serde_json::from_str::<MentionValue>(&json).unwrap(), v);
}

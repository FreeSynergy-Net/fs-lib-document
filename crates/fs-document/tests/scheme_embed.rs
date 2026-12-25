//! Embeds, old majors, the registry and the embed guard.

mod scheme_hosts;

use fs_lib_document::{
    export_with_handlers, import_with_handlers, Display, Document, EmbedGuard, EmbedRefusal,
    FsCall, MarkKind,
};
use scheme_hosts::{doc_with, places, Places, Reader};

fn embed_doc() -> Document {
    let mut d = doc_with("shown", None, "Hamburg");
    let id = d.blocks[0].marks.iter().next().unwrap().id;
    let m = d.blocks[0].marks.get_mut(id).unwrap();
    if let fs_lib_document::MarkValue::Mention(v) = &m.value {
        m.value = fs_lib_document::MarkValue::Mention(v.clone().with_display(Display::Embed));
    }
    d
}

#[test]
fn an_embed_is_written_as_an_image_only_for_a_word_declared_embeddable_and_read_only() {
    let yes = export_with_handlers(&embed_doc(), &Reader, &places(true));
    assert!(
        yes.contains("![Hamburg](fs:place.get@2?id=urn%3Ashown)"),
        "{yes}"
    );
    // the embedded content is never written, only the reference: the label stays the visible text
    let (back, _) = import_with_handlers(&yes, &places(true));
    let v = back.blocks[0]
        .marks
        .iter()
        .next()
        .unwrap()
        .mention_value()
        .unwrap()
        .clone();
    assert_eq!(v.display(), Display::Embed);
    // a word that is not declared embeddable is written as a chip (a link), and an image of it reads as a chip
    let no = export_with_handlers(&embed_doc(), &Reader, &places(false));
    assert!(
        no.contains("[Hamburg](fs:") && !no.contains("![Hamburg]"),
        "{no}"
    );
    let (chip, _) = import_with_handlers(
        "![Hamburg](fs:place.get@2?id=urn%3Ashown)\n",
        &places(false),
    );
    let v = chip.blocks[0]
        .marks
        .iter()
        .next()
        .unwrap()
        .mention_value()
        .unwrap()
        .clone();
    assert_eq!(v.display(), Display::Chip);
}

#[test]
fn an_embed_the_exporting_person_may_not_see_is_visible_text_only_and_the_same_for_hidden_and_unknown(
) {
    let mut a = embed_doc();
    let mut b = embed_doc();
    for (d, id) in [(&mut a, "hidden"), (&mut b, "unknown")] {
        *d = doc_with(id, None, "Hamburg");
        let m = d.blocks[0].marks.iter().next().unwrap().id;
        let mark = d.blocks[0].marks.get_mut(m).unwrap();
        if let fs_lib_document::MarkValue::Mention(v) = &mark.value {
            mark.value =
                fs_lib_document::MarkValue::Mention(v.clone().with_display(Display::Embed));
        }
    }
    let (ta, tb) = (
        export_with_handlers(&a, &Reader, &places(true)),
        export_with_handlers(&b, &Reader, &places(true)),
    );
    assert!(!ta.contains("fs:") && !ta.contains("hidden"), "{ta}");
    assert_eq!(ta.replace("hidden", ""), tb.replace("unknown", ""));
}

#[test]
fn an_older_major_reads_in_memory_and_is_counted_and_a_newer_major_stays_a_plain_link() {
    let (doc, report) = import_with_handlers(
        "[Hamburg](fs:place.get@1?place=urn%3Ashown)\n",
        &places(false),
    );
    assert_eq!((report.old_major, report.unreadable), (1, 0));
    assert_eq!(
        doc.blocks[0]
            .marks
            .iter()
            .filter(|m| m.kind == MarkKind::Mention)
            .count(),
        1
    );
    let (doc, report) =
        import_with_handlers("[Hamburg](fs:place.get@9?id=urn%3Ashown)\n", &places(false));
    assert_eq!((report.old_major, report.unreadable), (0, 1));
    assert!(doc.blocks[0].marks.iter().all(|m| m.kind == MarkKind::Link));
}

#[test]
fn a_second_handler_for_one_key_is_refused_and_a_name_given_twice_is_no_call() {
    let mut h = places(false);
    assert!(!h.register(Box::new(Places { embeddable: true })));
    assert_eq!(FsCall::read("fs:place.get?id=1&id=2"), None);
}

#[test]
fn the_embed_guard_refuses_a_cycle_and_too_deep_a_nesting() {
    let mut g = EmbedGuard::new(2);
    assert_eq!(g.enter("a"), Ok(()));
    assert_eq!(g.enter("a"), Err(EmbedRefusal::Cycle));
    assert_eq!(g.enter("b"), Ok(()));
    assert_eq!(g.enter("c"), Err(EmbedRefusal::TooDeep));
    g.leave();
    assert_eq!(g.enter("c"), Ok(()));
}

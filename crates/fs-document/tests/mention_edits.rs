//! The mention: how a chip is edited, checked and stored.

mod mention_fixtures;

use fs_lib_document::{
    extract_mentions, AltText, Block, Inline, InlineProblem, InlineText, LinkStyle, LinkValue,
    Mark, MarkKind, MarkSet, MarkValue, Op, Rank, Text,
};
use mention_fixtures::{doc, inline, value};

fn range(t: &InlineText, id: fs_lib_document::MarkId) -> Option<(usize, usize)> {
    t.marks().get(id).map(|m| (m.start, m.end))
}

fn text(t: &InlineText) -> String {
    t.text().to_string()
}

#[test]
fn typing_never_changes_the_alternative_text() {
    for at in [3, 4, 5] {
        let (mut t, m) = inline("shown");
        t.replace(at, at, "x").unwrap();
        let (a, b) = range(&t, m).unwrap();
        assert_eq!(t.text().slice(a..b), "HH", "typed at {at}");
    }
}

#[test]
fn an_edit_that_touches_a_mention_takes_it_whole() {
    for (a, b, left) in [(2, 4, "in, next door"), (4, 6, "in  next door")] {
        let (mut t, m) = inline("shown");
        let dead = t.replace(a, b, "").unwrap();
        assert_eq!(
            (text(&t), range(&t, m)),
            (left.to_owned(), None),
            "{a}..{b}"
        );
        assert!(dead.iter().any(|d| d.id == m));
    }
    // beside it nothing happens
    let (mut t, m) = inline("shown");
    t.replace(5, 6, "").unwrap();
    assert_eq!(range(&t, m), Some((3, 5)));
}

#[test]
fn a_mention_without_text_dies_only_strictly_inside() {
    for (a, b, lives) in [(3, 5, true), (1, 3, true), (2, 5, false)] {
        let mut t = InlineText::new(Text::new("in , x")).unwrap();
        let m = t.add_mark(Mark::mention(3, 3, value("shown"))).unwrap();
        t.replace(a, b, "yy").unwrap();
        assert_eq!(range(&t, m).is_some(), lives, "{a}..{b}");
    }
}

#[test]
fn the_alternative_text_has_its_own_step() {
    let (mut t, m) = inline("shown");
    t.set_alt(m, None).unwrap();
    assert_eq!(
        (text(&t), range(&t, m)),
        ("in , next door".into(), Some((3, 3)))
    );
    t.set_alt(m, Some(AltText::parse("a town").unwrap()))
        .unwrap();
    assert_eq!(range(&t, m), Some((3, 9)));
    assert!(AltText::parse("a\nb").is_err() && AltText::parse("\u{FFFC}").is_err());
    assert!(t.remove_mention(m).is_some());
    assert_eq!(text(&t), "in , next door");
    assert!(t.remove_mention(m).is_none());
}

#[test]
fn at_most_one_main_and_no_overlap() {
    let (mut t, first) = inline("shown");
    let second = t.add_mark(Mark::mention(7, 11, value("hidden"))).unwrap();
    assert_eq!(
        t.add_mark(Mark::mention(4, 8, value("gone"))),
        Err(InlineProblem::Overlap)
    );
    t.make_main(first).unwrap();
    t.make_main(second).unwrap();
    let mains: Vec<_> = t
        .mention_rows()
        .iter()
        .filter(|r| r.value().rank() == Rank::Main)
        .map(fs_lib_document::MentionRow::mark)
        .collect();
    assert_eq!(mains, [second]);
}

#[test]
fn a_kind_and_value_that_do_not_fit_are_refused() {
    let wrong = Mark::new(
        MarkKind::Mention,
        0,
        2,
        MarkValue::Link(LinkValue::new("x", LinkStyle::Inline)),
    );
    let mut t = InlineText::new(Text::new("ab")).unwrap();
    assert_eq!(t.add_mark(wrong.clone()), Err(InlineProblem::Mark));
    let mut block = Block::paragraph("ab");
    assert_eq!(block.add_mark(wrong.clone()), Err(InlineProblem::Mark));
    assert!(block.marks.is_empty());
    let written = serde_json::to_string(&wrong).unwrap();
    assert!(serde_json::from_str::<Mark>(&written).is_err());
}

#[test]
fn the_stored_form_round_trips_and_every_read_checks() {
    let (mut t, m) = inline("shown");
    t.make_main(m).unwrap();
    t.add_mark(Mark::new(MarkKind::Strong, 0, 2, MarkValue::None))
        .unwrap();
    let back = InlineText::from_whole(&t.to_whole()).unwrap();
    assert_eq!(back.to_whole(), t.to_whole());
    assert_eq!(back.mention_rows()[0].value(), t.mention_rows()[0].value());
    let json = serde_json::to_string(&t).unwrap();
    assert_eq!(serde_json::from_str::<InlineText>(&json).unwrap(), t);
    assert!(serde_json::from_str::<InlineText>(&json.replace("in HH", "in\\nH")).is_err());
    assert_eq!(
        InlineText::new(Text::new("a\u{2028}b")),
        Err(InlineProblem::NotOneParagraph)
    );
    assert!(t.replace(0, 0, "\n").is_err());
}

#[test]
fn removing_a_chip_is_one_undo_step() {
    let mut d = doc("shown", "HH");
    let before = d.clone();
    let (block, mention) = (d.blocks[0].id, extract_mentions(&d)[0].mark());
    let op = d.remove_mention_op(block, mention).unwrap();
    let undo = d.apply(&op).unwrap();
    assert_eq!(d.blocks[0].text.to_string(), "in  today");
    d.apply(&undo).unwrap();
    assert_eq!(d, before);
    // an edit that only touches the chip takes it whole, and undo brings it back
    let undo = d.apply(&Op::delete_text(block, 4, 5)).unwrap();
    assert_eq!(extract_mentions(&d).len(), 0);
    let redo = d.apply(&undo).unwrap();
    assert_eq!(d, before);
    d.apply(&redo).unwrap();
    assert_eq!(extract_mentions(&d).len(), 0);
}

#[test]
fn a_set_says_what_it_does_not_take_and_stays_as_it_was() {
    let mut set = MarkSet::new();
    let first = set.add(Mark::mention(0, 4, value("shown"))).unwrap();
    assert_eq!(
        set.add(Mark::mention(2, 6, value("gone"))),
        Err(InlineProblem::Overlap)
    );
    assert_eq!(set.len(), 1);
    assert!(set.get(first).is_some());
}

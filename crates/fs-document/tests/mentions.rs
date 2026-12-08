//! The mention: what may leave the model (no hidden name, no address) and how a chip is edited.

use fs_document::{
    export_markdown, export_with, extract_links, extract_mentions, import_markdown, AltText, Block,
    Document, ExportOptions, Inline, InlineProblem, InlineText, LinkStyle, LinkValue, Mark,
    MarkKind, MarkSet, MarkValue, MentionNames, MentionValue, Named, NobodySees, Op, Rank, Text,
    Told, Word,
};
use fs_types::{BasicValue, CheckedName, Language, Line, RecordAddress, ValueKindName};

fn value(id: &str) -> MentionValue {
    let address = RecordAddress::parse(&format!(
        "freesynergy://local/net.example.place?id=urn:{id}"
    ))
    .unwrap();
    MentionValue::new(address, ValueKindName::parse("Location").unwrap()).unwrap()
}

fn words() -> NobodySees {
    let line = |word| Line::plain(fs_types::Text::parse(word).unwrap());
    NobodySees::with(line("hidden"), line("deleted"))
}

/// Knows `urn:shown` and the deleted `urn:gone`; `urn:hidden` and an unknown id get the same answer.
struct Reader;

impl MentionNames for Reader {
    fn told(&self, mention: &MentionValue) -> Told {
        match mention.address().id().canonical().as_str() {
            "urn:shown" => Told::Name(Named::new(fs_types::Text::parse("Hamburg").unwrap())),
            "urn:gone" => Told::Gone,
            _ => Told::NotShown,
        }
    }
    fn word(&self, kind: &ValueKindName, which: Word) -> Line {
        words().word(kind, which)
    }
}

/// `in HH, next door`, with a mention over `HH` (chars 3..5).
fn inline(id: &str) -> (InlineText, fs_document::MarkId) {
    let mut t = InlineText::new(Text::new("in HH, next door")).unwrap();
    let mark = t.add_mark(Mark::mention(3, 5, value(id))).unwrap();
    (t, mark)
}

fn range(t: &InlineText, id: fs_document::MarkId) -> Option<(usize, usize)> {
    t.marks().get(id).map(|m| (m.start, m.end))
}

fn text(t: &InlineText) -> String {
    t.text().to_string()
}

fn doc(id: &str, alt: &str) -> Document {
    let mut block = Block::paragraph(&format!("in {alt} today"));
    block
        .add_mark(Mark::mention(3, 3 + alt.chars().count(), value(id)))
        .unwrap();
    let mut doc = Document::new();
    doc.blocks.push(block);
    doc
}

#[test]
fn hidden_and_unknown_give_the_same_output_in_every_exit() {
    for alt in ["", "a place"] {
        let (hidden, unknown) = (doc("hidden", alt), doc("unknown", alt));
        assert_eq!(
            export_with(&hidden, &Reader),
            export_with(&unknown, &Reader)
        );
        assert_eq!(
            export_markdown(&hidden, ExportOptions::default()),
            export_markdown(&unknown, ExportOptions::default())
        );
        assert_eq!(
            hidden.blocks[0].drawn(&Reader),
            unknown.blocks[0].drawn(&Reader)
        );
    }
    assert_eq!(
        doc("hidden", "").blocks[0].drawn(&Reader).as_str(),
        "in hidden today"
    );
}

#[test]
fn a_reader_gets_the_name_the_alternative_text_or_the_word_of_gone() {
    assert_eq!(
        inline("shown").0.drawn(&Reader).as_str(),
        "in Hamburg, next door"
    );
    assert_eq!(
        inline("hidden").0.drawn(&Reader).as_str(),
        "in HH, next door"
    );
    assert_eq!(
        inline("gone").0.drawn(&Reader).as_str(),
        "in deleted HH, next door"
    );
    assert_eq!(
        export_with(&doc("shown", "HH"), &Reader),
        "in Hamburg today\n"
    );
}

#[test]
fn no_export_carries_a_record_address_or_a_name_nobody_asked_for() {
    for alt in ["", "HH"] {
        let d = doc("shown", alt);
        for layers in [false, true] {
            let opts = ExportOptions {
                layers,
                ..ExportOptions::default()
            };
            let out = export_markdown(&d, opts);
            assert!(
                !out.contains("freesynergy") && !out.contains("Hamburg"),
                "{out}"
            );
        }
        assert!(!export_with(&d, &Reader).contains("freesynergy"));
    }
    // a link to a record address loses the link, not its text
    let mut block = Block::paragraph("see here");
    block
        .add_mark(Mark::new(
            MarkKind::Link,
            4,
            8,
            MarkValue::Link(LinkValue::new(
                "freesynergy://local/net.example.place?id=urn:x",
                LinkStyle::Inline,
            )),
        ))
        .unwrap();
    let mut d = Document::new();
    d.blocks.push(block);
    assert_eq!(export_markdown(&d, ExportOptions::default()), "see here\n");
    let imported = import_markdown("[x](freesynergy://local/m?id=urn:a)\n\nmore\n");
    assert!(!export_markdown(&imported, ExportOptions::default()).contains("freesynergy"));
}

#[test]
fn mentions_are_rows_of_their_own_and_never_link_rows() {
    let d = doc("shown", "HH");
    assert_eq!(extract_links(&d).len(), 0);
    let rows = extract_mentions(&d);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].range(), 3..5);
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
        .map(fs_document::MentionRow::mark)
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
fn the_shared_words_are_data_and_say_where_the_alternative_text_goes() {
    struct Gone(&'static str);
    impl MentionNames for Gone {
        fn told(&self, _: &MentionValue) -> Told {
            Told::Gone
        }
        fn word(&self, kind: &ValueKindName, which: Word) -> Line {
            let word = Line::plain(fs_types::Text::parse(self.0).unwrap());
            NobodySees::with(Line::default(), word).word(kind, which)
        }
    }
    let t = inline("gone").0;
    assert_eq!(
        t.drawn(&Gone("{{alt}} (weg)")).as_str(),
        "in HH (weg), next door"
    );
}

#[test]
fn without_words_of_a_host_a_point_mention_shows_the_shipped_hidden_word() {
    let (hidden, unknown) = (doc("hidden", ""), doc("unknown", ""));
    let out = export_markdown(&hidden, ExportOptions::default());
    assert_eq!(out, "in hidden today\n");
    assert_eq!(out, export_markdown(&unknown, ExportOptions::default()));
}

#[test]
fn replaced_words_are_never_empty() {
    let line = |w: &str| Line::plain(fs_types::Text::parse(w).unwrap());
    let d = doc("hidden", "");
    assert_eq!(
        export_with(&d, &NobodySees::with(line("secret"), line("gone"))),
        "in secret today\n"
    );
    for empty in [Line::default(), line("{{alt}}")] {
        let nobody = NobodySees::with(empty.clone(), empty);
        assert_eq!(export_with(&d, &nobody), "in hidden today\n");
    }
    let mut german = Line::default();
    german.set(
        Some(Language::parse("de").unwrap()),
        fs_types::Text::parse("geheim").unwrap(),
    );
    let nobody = NobodySees::with(german, Line::default());
    assert_eq!(export_with(&d, &nobody), "in geheim today\n");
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

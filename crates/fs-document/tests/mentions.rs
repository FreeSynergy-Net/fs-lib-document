//! The mention: what may leave the model (no hidden name, no address).

mod mention_fixtures;

use fs_lib_document::{
    export_markdown, export_with, extract_links, extract_mentions, import_markdown, Block,
    Document, ExportOptions, Inline, LinkStyle, LinkValue, Mark, MarkKind, MarkValue, MentionNames,
    MentionValue, Named, NobodySees, Told, Word,
};
use fs_kernel_types::{BasicValue, Language, Line, ValueKindName};
use mention_fixtures::{doc, inline};

fn words() -> NobodySees {
    let line = |word| Line::plain(fs_kernel_types::Text::parse(word).unwrap());
    NobodySees::with(line("hidden"), line("deleted"))
}

/// Knows `urn:shown` and the deleted `urn:gone`; `urn:hidden` and an unknown id get the same answer.
struct Reader;

impl MentionNames for Reader {
    fn told(&self, mention: &MentionValue) -> Told {
        match mention.address().id().canonical().as_str() {
            "urn:shown" => Told::Name(Named::new(fs_kernel_types::Text::parse("Hamburg").unwrap())),
            "urn:gone" => Told::Gone,
            _ => Told::NotShown,
        }
    }
    fn word(&self, kind: &ValueKindName, which: Word) -> Line {
        words().word(kind, which)
    }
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
fn the_shared_words_are_data_and_say_where_the_alternative_text_goes() {
    struct Gone(&'static str);
    impl MentionNames for Gone {
        fn told(&self, _: &MentionValue) -> Told {
            Told::Gone
        }
        fn word(&self, kind: &ValueKindName, which: Word) -> Line {
            let word = Line::plain(fs_kernel_types::Text::parse(self.0).unwrap());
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
    let line = |w: &str| Line::plain(fs_kernel_types::Text::parse(w).unwrap());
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
        fs_kernel_types::Text::parse("geheim").unwrap(),
    );
    let nobody = NobodySees::with(german, Line::default());
    assert_eq!(export_with(&d, &nobody), "in geheim today\n");
}

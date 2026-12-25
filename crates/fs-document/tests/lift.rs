//! Lift and put back (rows of the proof): round trip, one edit, conflict, a mark that survives, attribute-only change, read-only lens.

use fs_lib_document::*;
mod common;

const HOME: &str = "doc-1";

fn doc3() -> (Document, [uuid::Uuid; 3]) {
    let mut d = Document::new();
    let mut ids = [uuid::Uuid::nil(); 3];
    for (i, t) in ["first paragraph", "second paragraph here", "third"]
        .iter()
        .enumerate()
    {
        let b = Block::paragraph(t);
        ids[i] = b.id;
        d.blocks.push(b);
    }
    (d, ids)
}

fn lifted(d: &Document, id: uuid::Uuid) -> WorkingCopy {
    lift(d, HOME, id, &Identity, &CanonicalJson).expect("the block exists")
}

#[test]
fn a_copy_put_back_without_a_change_gives_no_op_and_the_same_version() {
    let (mut d, ids) = doc3();
    let before = d.clone();
    let copy = lifted(&d, ids[1]);
    let done = put_back(&mut d, &copy, &Identity, &CanonicalJson).unwrap();
    assert_eq!(done.ops, vec![]);
    assert_eq!(d, before);
    assert_eq!(done.now, copy.ticket.expect);
}

#[test]
fn a_text_change_in_the_copy_is_one_edit_and_the_other_blocks_stay_equal() {
    let (mut d, ids) = doc3();
    let before = d.clone();
    let mut copy = lifted(&d, ids[1]);
    copy.block.splice(7, 16, "paragraphs"); // "second paragraph here" -> "second paragraphs here"
    let done = put_back(&mut d, &copy, &Identity, &CanonicalJson).unwrap();
    assert_eq!(done.ops.len(), 1);
    assert!(matches!(done.ops[0], Op::Edit { .. }));
    assert_eq!(
        d.blocks[1].text.slice(0..d.blocks[1].text.len()),
        "second paragraphs here"
    );
    assert_eq!(d.blocks[0], before.blocks[0]);
    assert_eq!(d.blocks[2], before.blocks[2]);
}

#[test]
fn a_change_of_the_same_block_in_between_is_a_conflict_and_another_block_is_not() {
    let (mut d, ids) = doc3();
    let mut copy = lifted(&d, ids[1]);
    copy.block.insert(0, "X ");
    d.apply(&Op::insert_text(ids[0], 0, "elsewhere ")).unwrap();
    assert!(put_back(&mut d, &copy, &Identity, &CanonicalJson).is_ok());

    let (mut d, ids) = doc3();
    let mut copy = lifted(&d, ids[1]);
    copy.block.insert(0, "X ");
    d.apply(&Op::insert_text(ids[1], 0, "other ")).unwrap();
    let before = d.clone();
    let err = put_back(&mut d, &copy, &Identity, &CanonicalJson).unwrap_err();
    assert!(matches!(err, PutBackError::Conflict { .. }));
    assert_eq!(d, before, "a conflict applies nothing");
}

#[test]
fn a_mark_in_an_untouched_span_survives_a_change_of_another_span() {
    let (mut d, ids) = doc3();
    let strong = Mark::new(MarkKind::Strong, 0, 6, MarkValue::None); // "second"
    let mark_id = strong.id;
    d.apply(&Op::AddMark {
        block: ids[1],
        mark: strong,
    })
    .unwrap();
    let mut copy = lifted(&d, ids[1]);
    let at = copy.block.text.len();
    copy.block.insert(at, "!");
    let done = put_back(&mut d, &copy, &Identity, &CanonicalJson).unwrap();
    assert!(
        done.ops.iter().all(|o| matches!(o, Op::Edit { .. })),
        "only the text edit: {:?}",
        done.ops
    );
    let m = d.blocks[1]
        .marks
        .get(mark_id)
        .expect("the mark kept its id");
    assert_eq!((m.start, m.end), (0, 6));
}

#[test]
fn an_attribute_only_change_emits_only_set_attrs() {
    let (mut d, ids) = doc3();
    let mut copy = lifted(&d, ids[2]);
    copy.block.attrs.extra.insert("glue".into(), "tight".into());
    let done = put_back(&mut d, &copy, &Identity, &CanonicalJson).unwrap();
    assert_eq!(done.ops.len(), 1);
    assert!(matches!(done.ops[0], Op::SetAttrs { .. }));
}

/// A lens that drops what it does not model: the `extra` attribute.
struct Lossy;
impl Lens for Lossy {
    fn lift(&self, home: &Block) -> Block {
        let mut b = home.clone();
        b.attrs.extra.clear();
        b
    }
    fn lower(&self, work: &Block) -> Block {
        work.clone()
    }
}

#[test]
fn a_lens_that_does_not_bring_a_block_back_exactly_makes_the_copy_read_only() {
    let (mut d, ids) = doc3();
    d.blocks[1].attrs.extra.insert("hint".into(), "kept".into());
    // an exact lens: a block with an unknown extra attribute round trips byte-equal after a change of another span
    let mut copy = lifted(&d, ids[1]);
    assert_eq!(copy.read_only, None);
    copy.block.insert(0, "A ");
    put_back(&mut d, &copy, &Identity, &CanonicalJson).unwrap();
    assert_eq!(
        d.blocks[1].attrs.extra.get("hint").map(String::as_str),
        Some("kept")
    );
    // the lossy lens: lift works, put-back is refused with a named reason
    let copy = lift(&d, HOME, ids[1], &Lossy, &CanonicalJson).unwrap();
    assert_eq!(copy.read_only, Some(ReadOnly::LensLosesContent));
    let err = put_back(&mut d, &copy, &Lossy, &CanonicalJson).unwrap_err();
    assert_eq!(err, PutBackError::ReadOnly(ReadOnly::LensLosesContent));
}

#[test]
fn a_removed_block_cannot_be_put_back() {
    let (mut d, ids) = doc3();
    let copy = lifted(&d, ids[2]);
    d.apply(&Op::RemoveBlock { block: ids[2] }).unwrap();
    assert_eq!(
        put_back(&mut d, &copy, &Identity, &CanonicalJson).unwrap_err(),
        PutBackError::Gone
    );
}

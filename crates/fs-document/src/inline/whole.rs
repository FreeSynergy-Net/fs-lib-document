//! The inline text as the value of a whole: it writes and reads itself.
//!
//! Pattern: Adapter between the model and [`fs_kernel_types::WholeValue`]. Parts: `text` (one leaf), `marks` (a whole each:
//! `kind`, `start`, `end` and the payload of the kind). No mark id, no name, no alternative text outside `text`.

use super::contract::Inline;
use super::mention::{Display, MentionValue, Rank};
use super::problem::InlineProblem;
use super::text::InlineText;
use super::value_mark::{ValueMark, ValueType};
use crate::id::Uuid;
use crate::mark::{LinkStyle, LinkValue, Mark, MarkValue, Registry};
use crate::text::Text;
use fs_kernel_types::{
    CheckedName, PartName, PartValue, Piece, RecordAddress, RelativeTo, ValueKindName, WholeValue,
    Written,
};

/// The written words of the link styles.
const STYLES: [(LinkStyle, &str); 4] = [
    (LinkStyle::Inline, "inline"),
    (LinkStyle::Autolink, "autolink"),
    (LinkStyle::Wiki, "wiki"),
    (LinkStyle::Embed, "embed"),
];

fn part(name: &str, pieces: Vec<Piece>) -> Option<PartValue> {
    Some(PartValue::new(PartName::parse(name).ok()?, pieces))
}

fn leaf(name: &str, text: &str) -> Option<PartValue> {
    part(name, vec![Piece::Leaf(Written::new(text))])
}

fn write_mark(m: &Mark) -> Option<WholeValue> {
    let mut parts = vec![
        leaf("kind", m.kind.mark_name().as_str()),
        leaf("start", &m.start.to_string()),
        leaf("end", &m.end.to_string()),
    ];
    match &m.value {
        MarkValue::Mention(v) => {
            parts.push(leaf("address", &v.address().to_string()));
            parts.push(leaf("type", v.kind().as_str()));
            parts.push(v.role().and_then(|r| leaf("role", r.as_str())));
            parts.push(v.pinned().and_then(|n| leaf("pinned", &n.to_string())));
            parts.push(
                (v.display() == Display::Embed)
                    .then(|| leaf("display", "embed"))
                    .flatten(),
            );
            parts.push(
                (v.rank() == Rank::Main)
                    .then(|| leaf("rank", "main"))
                    .flatten(),
            );
        }
        MarkValue::Value(v) => {
            parts.push(leaf("type", v.value_type().word()));
            parts.push(leaf("value", v.canonical()));
        }
        MarkValue::Link(l) => {
            parts.push(leaf("path", &l.path));
            parts.push(l.title.as_deref().and_then(|t| leaf("title", t)));
            parts.push(l.target.and_then(|t| leaf("target", &t.to_string())));
            let style = STYLES.iter().find(|(s, _)| *s == l.style);
            parts.push(style.and_then(|(_, word)| leaf("style", word)));
        }
        // how emphasis was written in a file is not part of the value
        _ => {}
    }
    WholeValue::new(parts.into_iter().flatten().collect()).ok()
}

/// The parts of one mark, each taken once; what is left over is unknown and refuses the value.
struct Reading<'a>(Vec<&'a PartValue>);

impl<'a> Reading<'a> {
    fn optional(&mut self, name: &str) -> Result<Option<&'a str>, InlineProblem> {
        let Some(at) = self.0.iter().position(|p| p.name().as_str() == name) else {
            return Ok(None);
        };
        match self.0.remove(at).pieces() {
            [Piece::Leaf(text)] => Ok(Some(text.as_str())),
            _ => Err(InlineProblem::Shape),
        }
    }

    fn needed(&mut self, name: &str) -> Result<&'a str, InlineProblem> {
        self.optional(name)?.ok_or(InlineProblem::Shape)
    }

    fn offset(&mut self, name: &str) -> Result<usize, InlineProblem> {
        self.needed(name)?.parse().map_err(|_| InlineProblem::Shape)
    }
}

fn read_mention(r: &mut Reading<'_>) -> Result<MentionValue, InlineProblem> {
    let bad = |_| InlineProblem::Shape;
    let address = RecordAddress::parse(r.needed("address")?).map_err(bad)?;
    let kind = ValueKindName::parse(r.needed("type")?).map_err(bad)?;
    let rank = match r.optional("rank")? {
        None => Rank::Plain,
        Some("main") => Rank::Main,
        Some(_) => return Err(InlineProblem::Shape),
    };
    // a stored value of the old name `relativeTo` is read as the role (one data read; the old name is not written any more)
    let role = match (r.optional("role")?, r.optional("relativeTo")?) {
        (Some(_), Some(_)) => return Err(InlineProblem::Shape),
        (Some(word), None) | (None, Some(word)) => Some(RelativeTo::from_text(word)),
        (None, None) => None,
    };
    let pinned = match r.optional("pinned")? {
        None => None,
        Some(n) => Some(n.parse::<u64>().map_err(|_| InlineProblem::Shape)?),
    };
    let display = match r.optional("display")? {
        None => Display::Chip,
        Some("embed") => Display::Embed,
        Some(_) => return Err(InlineProblem::Shape),
    };
    MentionValue::new(address, kind)
        .and_then(|v| v.with_role(role))
        .map(|v| v.with_rank(rank).with_pinned(pinned).with_display(display))
        .map_err(bad)
}

fn read_value(r: &mut Reading<'_>) -> Result<ValueMark, InlineProblem> {
    let ty = ValueType::from_word(r.needed("type")?).ok_or(InlineProblem::Shape)?;
    ValueMark::new(ty, r.needed("value")?).map_err(|_| InlineProblem::Shape)
}

fn read_link(r: &mut Reading<'_>) -> Result<LinkValue, InlineProblem> {
    let path = r.needed("path")?.to_owned();
    let title = r.optional("title")?.map(str::to_owned);
    let target = r
        .optional("target")?
        .map(|t| Uuid::parse_str(t).map_err(|_| InlineProblem::Shape))
        .transpose()?;
    let word = r.needed("style")?;
    let (style, _) = STYLES
        .iter()
        .find(|(_, w)| *w == word)
        .ok_or(InlineProblem::Shape)?;
    Ok(LinkValue {
        target,
        path,
        title,
        style: *style,
    })
}

fn read_mark(piece: &Piece) -> Result<Mark, InlineProblem> {
    let Piece::Whole(value) = piece else {
        return Err(InlineProblem::Shape);
    };
    let mut r = Reading(value.parts().iter().collect());
    let word = r.needed("kind")?;
    let kind = Registry::all()
        .iter()
        .find(|s| s.name == word && s.inline)
        .ok_or(InlineProblem::Mark)?
        .kind;
    let (start, end) = (r.offset("start")?, r.offset("end")?);
    if start > end {
        return Err(InlineProblem::Range);
    }
    let value = match kind {
        crate::mark::MarkKind::Mention => MarkValue::Mention(read_mention(&mut r)?),
        crate::mark::MarkKind::Value => MarkValue::Value(read_value(&mut r)?),
        crate::mark::MarkKind::Link => MarkValue::Link(read_link(&mut r)?),
        _ => MarkValue::None,
    };
    if !r.0.is_empty() {
        return Err(InlineProblem::Shape);
    }
    Ok(Mark::new(kind, start, end, value))
}

impl InlineText {
    /// The stored and wire form.
    #[must_use]
    pub fn to_whole(&self) -> WholeValue {
        let marks: Vec<Piece> = self
            .marks()
            .iter()
            .filter_map(write_mark)
            .map(Piece::Whole)
            .collect();
        let mut parts = vec![leaf("text", &self.text().to_string())];
        if !marks.is_empty() {
            parts.push(part("marks", marks));
        }
        // the two names differ, so this cannot refuse
        WholeValue::new(parts.into_iter().flatten().collect()).unwrap_or_default()
    }

    /// Read the stored form.
    ///
    /// # Errors
    /// An unknown part, mark kind or word, or a value that breaks a rule of the text.
    pub fn from_whole(value: &WholeValue) -> Result<Self, InlineProblem> {
        let mut text = None;
        let mut marks = Vec::new();
        for p in value.parts() {
            match (p.name().as_str(), p.pieces()) {
                ("text", [Piece::Leaf(t)]) => text = Some(Text::new(t.as_str())),
                ("marks", pieces) => {
                    marks = pieces.iter().map(read_mark).collect::<Result<_, _>>()?;
                }
                _ => return Err(InlineProblem::Shape),
            }
        }
        Self::of(text.ok_or(InlineProblem::Shape)?, marks)
    }
}

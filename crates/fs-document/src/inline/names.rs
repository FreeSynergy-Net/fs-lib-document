//! What a reader is told about a mention, and the text that is drawn for it.
//!
//! Pattern: Strategy ([`MentionNames`]) with a Null Object ([`NobodySees`]). The drawn piece is composed here, once,
//! for every exit (drawing, tooltip, accessible name, copy, export).

use super::mention::MentionValue;
use crate::mark::MarkSet;
use crate::template::find_placeholders;
use crate::text::Text;
use fs_types::{BasicValue, LanguageChain, Line, ValueKindName};

/// Pattern: Value Object - the name of a target as its owner tells it to this reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named(fs_types::Text);

impl Named {
    /// This name.
    #[must_use]
    pub fn new(name: fs_types::Text) -> Self {
        Self(name)
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &fs_types::Text {
        &self.0
    }
}

/// Pattern: Value Object - the owner's answer about one target.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Told {
    /// The reader sees it.
    Name(Named),
    /// It was deleted (told only to who may read it).
    Gone,
    /// Hidden, unknown and no right: one answer, so they cannot be told apart.
    NotShown,
}

/// Pattern: Value Object - which shared word stands for a target that is not named. A closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// For a target that is not shown.
    Hidden,
    /// For a deleted target.
    Gone,
}

/// Pattern: Strategy - what THIS reader is told about one mention target.
pub trait MentionNames {
    /// Asked per mention; the host asks the owners in batches before.
    fn told(&self, mention: &MentionValue) -> Told;

    /// The shared word, chosen by the STORED kind only, never by asking whether the target exists.
    fn word(&self, kind: &ValueKindName, which: Word) -> Line;

    /// The languages of this reader; without them the untagged value of a word is written.
    fn languages(&self) -> Option<&LanguageChain> {
        None
    }
}

/// Pattern: Null Object - a reader who is shown no target: what every output uses that was given no names.
///
/// The shared words are data handed in by the host (`mention.hidden` / `mention.gone` of the text module). The
/// `Default` has none: no word is invented here, a mention without an alternative text is then written as nothing.
#[derive(Clone, Debug, Default)]
pub struct NobodySees {
    hidden: Line,
    gone: Line,
    languages: Option<LanguageChain>,
}

impl NobodySees {
    /// With the shared words for a target that is not shown and for a deleted one.
    #[must_use]
    pub fn with(hidden: Line, gone: Line) -> Self {
        Self {
            hidden,
            gone,
            languages: None,
        }
    }

    /// In the languages of this reader.
    #[must_use]
    pub fn in_languages(mut self, chain: LanguageChain) -> Self {
        self.languages = Some(chain);
        self
    }
}

impl MentionNames for NobodySees {
    fn told(&self, _mention: &MentionValue) -> Told {
        Told::NotShown
    }

    fn word(&self, _kind: &ValueKindName, which: Word) -> Line {
        match which {
            Word::Hidden => self.hidden.clone(),
            Word::Gone => self.gone.clone(),
        }
    }

    fn languages(&self) -> Option<&LanguageChain> {
        self.languages.as_ref()
    }
}

/// Pattern: Value Object - a text as one reader reads it: names or alternative texts in place, no address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawnText(String);

impl DrawnText {
    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn word(names: &dyn MentionNames, kind: &ValueKindName, which: Word) -> String {
    let line = names.word(kind, which);
    let value = match names.languages() {
        Some(chain) => line.show(chain).into_value(),
        None => line.untagged(),
    };
    value.map(BasicValue::canonical).unwrap_or_default()
}

fn piece(mention: &MentionValue, alt: &str, names: &dyn MentionNames) -> String {
    match names.told(mention) {
        Told::Name(told) => told.name().canonical(),
        Told::NotShown if alt.is_empty() => word(names, mention.kind(), Word::Hidden),
        Told::NotShown => alt.to_owned(),
        Told::Gone => beside(&word(names, mention.kind(), Word::Gone), alt),
    }
}

/// A word with the alternative text. Where it stands is part of the word (`{{alt}}`, the placeholder of
/// [`crate::template`]); a word that names no place has it after itself.
fn beside(word: &str, alt: &str) -> String {
    let Some(place) = find_placeholders(word)
        .into_iter()
        .find(|p| p.name == "alt")
    else {
        let parts = [word, alt].map(str::to_owned);
        return parts
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
    };
    let before: String = word.chars().take(place.start).collect();
    let after: String = word.chars().skip(place.end).collect();
    format!("{before}{alt}{after}").trim().to_owned()
}

/// Write what this reader reads over every mention and take the mention marks out; other marks follow.
pub(crate) fn draw(text: &mut Text, marks: &mut MarkSet, names: &dyn MentionNames) {
    let mentions: Vec<_> = marks
        .iter()
        .filter(|m| m.mention_value().is_some())
        .cloned()
        .collect();
    for m in &mentions {
        marks.remove(m.id);
    }
    // back to front, so the offsets of those still to come stay right
    for m in mentions.iter().rev() {
        let Some(value) = m.mention_value() else {
            continue;
        };
        let end = m.end.min(text.len());
        let start = m.start.min(end);
        let drawn = piece(value, &text.slice(start..end), names);
        text.delete(start..end);
        text.insert(start, &drawn);
        marks.on_splice(start, end, drawn.chars().count());
    }
}

pub(crate) fn drawn(text: &Text, marks: &MarkSet, names: &dyn MentionNames) -> DrawnText {
    let (mut text, mut marks) = (text.clone(), marks.clone());
    draw(&mut text, &mut marks, names);
    DrawnText(text.to_string())
}

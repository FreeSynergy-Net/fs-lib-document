//! The shipped shared words of a mention: the default values of the text module's `mention.hidden` and
//! `mention.gone`. A host replaces them with `NobodySees::with`.
//!
//! Pattern: none (constants as data, one value per language; the entry without a language is the English one).

use fs_kernel_types::{BasicValue, Language, Line, Text};

type Entries = [(Option<&'static str>, &'static str)];

const HIDDEN: &Entries = &[
    (None, "hidden"),
    (Some("en"), "hidden"),
    (Some("de"), "verborgen"),
];

const GONE: &Entries = &[
    (None, "deleted"),
    (Some("en"), "deleted"),
    (Some("de"), "gelöscht"),
];

pub(super) fn hidden() -> Line {
    line(HIDDEN)
}

pub(super) fn gone() -> Line {
    line(GONE)
}

fn line(entries: &Entries) -> Line {
    let mut line = Line::default();
    for (tag, word) in entries {
        if let Ok(text) = Text::parse(word) {
            line.set(tag.and_then(|t| Language::parse(t).ok()), text);
        }
    }
    line
}

//! The handler of one word: the object that knows how its call is written, read, shown and converted.
//!
//! Pattern: Strategy + Registry. The module that declares a word owns its handler; the host registers it by command key (named in the
//! module's signed catalog) in [`Handlers`]. The parser knows ONE grammar (a Markdown link or image with an `fs:` URI) and dispatches by
//! key: no pattern per handler, so no ordering and no runaway matching. The flags `embeddable` and `read_only` are methods the host fills
//! from the catalog; the lib never reads the catalog.

use super::fs_form::FsCall;
use crate::inline::MentionValue;

/// What a handler made of a call it read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadMention {
    /// The mention, in the CURRENT form of the word, in memory only.
    pub value: MentionValue,
    /// The call was written for an older major version (read tolerantly; stored text is rewritten only when a person writes the block).
    pub old_major: bool,
}

/// The handler of one command key.
pub trait Handler {
    /// The dotted command key, e.g. `place.get`.
    fn key(&self) -> &str;
    /// The current major version of the word.
    fn major(&self) -> u32;
    /// The catalog declares the word embeddable (it may be shown in place).
    fn embeddable(&self) -> bool;
    /// The catalog declares the word read-only and free of side effects (the only kind that is shown without a click).
    fn read_only(&self) -> bool;
    /// Does this handler write the mention `value`?
    fn handles(&self, value: &MentionValue) -> bool;
    /// The named parameters of `value` (the host decides how an address becomes a parameter).
    fn write(&self, value: &MentionValue) -> Option<Vec<(String, String)>>;
    /// The mention a call stands for, `None` when its parameters do not read or its major is newer than this handler knows.
    fn read(&self, call: &FsCall) -> Option<ReadMention>;
}

/// The registered handlers; empty = nothing is written or read as a reference.
#[derive(Default)]
pub struct Handlers {
    list: Vec<Box<dyn Handler>>,
}

impl Handlers {
    /// No handler.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a handler. A second handler for the same key is refused (one word, one owner): it is not added and `false` is returned.
    pub fn register(&mut self, handler: Box<dyn Handler>) -> bool {
        if self.by_key(handler.key()).is_some() {
            return false;
        }
        self.list.push(handler);
        true
    }

    /// The handler of `key`.
    #[must_use]
    pub fn by_key(&self, key: &str) -> Option<&dyn Handler> {
        self.list.iter().find(|h| h.key() == key).map(|h| &**h)
    }

    /// The handler that writes `value`.
    #[must_use]
    pub fn for_mention(&self, value: &MentionValue) -> Option<&dyn Handler> {
        self.list.iter().find(|h| h.handles(value)).map(|h| &**h)
    }
}

//! The handler of one word: the object that knows how its call is written, read, shown and converted.
//!
//! Pattern: Strategy + Registry. The module that declares a word owns its handler; the host registers it by command key (named in the
//! module's signed catalog) in [`Handlers`]. The parser knows ONE grammar (a Markdown link or image with an `fs:` URI) and dispatches by
//! key: no pattern per handler, so no ordering and no runaway matching. The flags `embeddable` and `read_only` are methods the host fills
//! from the catalog; the lib never reads the catalog.

use super::fs_form::FsCall;
use crate::inline::MentionValue;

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
    /// The mention a call stands for, in the CURRENT form of the word, `None` when its parameters do not read. The library has already
    /// refused a call of a newer major than [`Handler::major`] and counts a call of an older major, so a handler only has to read the
    /// parameters of the older forms it still knows.
    fn read(&self, call: &FsCall) -> Option<MentionValue>;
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

    /// The handler that writes `value`: `None` when no handler or MORE THAN ONE handler claims it (an overlap is never settled by the
    /// order of registration; the mention is then written as visible text only).
    #[must_use]
    pub fn for_mention(&self, value: &MentionValue) -> Option<&dyn Handler> {
        let mut found = self.list.iter().filter(|h| h.handles(value));
        let first = found.next()?;
        found.next().is_none().then_some(&**first)
    }

    /// Is a handler registered for `key`? (The one registry of the `fs:` words: a word nobody owns is an error for the descriptions.)
    #[must_use]
    pub fn is_registered(&self, key: &str) -> bool {
        self.by_key(key).is_some()
    }

    /// The registered keys, in the order of registration.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.list.iter().map(|h| h.key())
    }
}

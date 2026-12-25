//! The guard of embedding: how deep a reader follows embeds, and never into a cycle.
//!
//! Pattern: Guard (a path of the targets being drawn). The host that draws an embed calls `enter` before it draws the target and `leave`
//! after; a refusal is shown as the one neutral placeholder, the same as for a hidden or unknown target.

/// Why an embed is not followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbedRefusal {
    /// The nesting is deeper than the budget allows.
    TooDeep,
    /// The target is already being drawn above (it contains itself).
    Cycle,
}

/// The deepest nesting any host may ask for: a larger budget is refused, never cut.
pub const MAX_EMBED_DEPTH: usize = 8;

/// A host asked for a nesting budget above [`MAX_EMBED_DEPTH`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepthAboveCeiling {
    /// What the host asked for.
    pub asked: usize,
}

/// The targets being drawn, outermost first.
#[derive(Clone, Debug)]
pub struct EmbedGuard {
    max_depth: usize,
    path: Vec<String>,
}

impl EmbedGuard {
    /// A guard that follows at most `max_depth` nested embeds.
    ///
    /// # Errors
    /// [`DepthAboveCeiling`] when `max_depth` is above [`MAX_EMBED_DEPTH`]: the budget is never cut silently, so the host learns
    /// that it asked for more than a reader will ever follow.
    pub fn new(max_depth: usize) -> Result<Self, DepthAboveCeiling> {
        if max_depth > MAX_EMBED_DEPTH {
            return Err(DepthAboveCeiling { asked: max_depth });
        }
        Ok(Self {
            max_depth,
            path: Vec::new(),
        })
    }

    /// How many nested embeds this guard follows.
    #[must_use]
    pub fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// Start drawing the target `id`.
    ///
    /// # Errors
    /// [`EmbedRefusal`]: nothing was entered, so `leave` must not be called for it.
    pub fn enter(&mut self, id: &str) -> Result<(), EmbedRefusal> {
        if self.path.iter().any(|p| p == id) {
            return Err(EmbedRefusal::Cycle);
        }
        if self.path.len() >= self.max_depth {
            return Err(EmbedRefusal::TooDeep);
        }
        self.path.push(id.to_owned());
        Ok(())
    }

    /// Done drawing the last entered target.
    pub fn leave(&mut self) {
        self.path.pop();
    }
}

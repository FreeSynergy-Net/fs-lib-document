//! `fs-lib-document`: text + layers core of the FreeSynergy wiki (ADR 0033, 0034, 0042).
//!
//! Pattern map: see `DESIGN.md`. Entry points: [`Document`] (model), [`Op`] / [`History`]
//! (commands), [`import_markdown`] / [`export_markdown`] (Markdown adapter behind the
//! [`Importer`] / [`Exporter`] traits).
#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// Pedantic lints that would only add noise to this crate's small, documented API:
// results of pure getters/builders are used by callers anyway, and names repeat their module
// on purpose (`markdown::import_markdown`).
#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions
)]

pub mod anchor;
pub mod component;
pub mod doc;
pub mod external;
pub mod format;
pub mod history;
pub mod id;
pub mod inline;
pub mod lift;
pub mod links;
pub mod mark;
pub mod markdown;
pub mod ops;
pub mod template;
pub mod text;

pub use anchor::{Anchor, Bias};
pub use component::{find_components, ComponentRef, ComponentSpec, DataSource};
pub use doc::{Align, Block, BlockAttrs, BlockKind, Container, Document, Source};
pub use external::{
    diff_edits, import_external, plan_external_import, plan_external_import_with, TextEdit,
};
pub use format::{Exporter, Importer};
pub use history::{History, Retention, Step};
pub use inline::{
    AltText, Display, DrawnText, Inline, InlineProblem, InlineText, MarkId, MentionNames,
    MentionRow, MentionValue, Named, NoSuchMention, NobodySees, Rank, Told, ValueMark, ValueType,
    Word,
};
pub use lift::{
    lift, put_back, Applied, BlockFingerprint, CanonicalJson, Fingerprint, Identity, Lens,
    PutBackError, ReadOnly, Ticket, WorkingCopy,
};
pub use links::{
    backlinks, extract_links, extract_mentions, moved_path, rewrite_links, rewrite_links_with,
    DocOps, LinkRewriter, LinkRow, MovePrefix,
};
pub use mark::{
    Expand, KindSpec, LinkStyle, LinkValue, Mark, MarkBehavior, MarkKind, MarkSet, MarkValue,
    Overlap, Registry, REGISTRY,
};
pub use markdown::{
    export_markdown, export_markdown_report, export_with, export_with_handlers, import_markdown,
    import_with_handlers, DepthAboveCeiling, EmbedGuard, EmbedRefusal, ExportOptions, ExportReport,
    FsCall, Handler, Handlers, ImportReport, Inexact, MarkWriter, MarkdownExporter,
    MarkdownImporter, MdSyntax, FS_SCHEME, MAX_EMBED_DEPTH,
};
pub use ops::{ApplyError, Command, Op};
pub use template::{instantiate, instantiate_str, DateTime, TemplateError, Values};
pub use text::{RopeStorage, Snap, Text, TextStorage};

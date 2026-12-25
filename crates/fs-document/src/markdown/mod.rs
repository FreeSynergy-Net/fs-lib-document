//! Markdown adapter: import to the block model and export back (ADR 0042).
//!
//! Pattern: Adapter — [`MarkdownImporter`] / [`MarkdownExporter`] implement the format
//! traits; `import` and `export` hold the (pulldown-cmark based) machinery.

mod adapter;
mod embed;
mod export;
mod fs_form;
mod handler;
mod import;
mod schemes;
mod syntax;

pub use adapter::{MarkdownExporter, MarkdownImporter};
pub use embed::{DepthAboveCeiling, EmbedGuard, EmbedRefusal, MAX_EMBED_DEPTH};
pub use export::{
    export_blocks, export_blocks_report, export_markdown, export_markdown_report, export_with,
    ExportOptions, ExportReport, Inexact,
};
pub use fs_form::{FsCall, FS_SCHEME};
pub use handler::{Handler, Handlers};
pub(crate) use import::import_plain;
pub use import::{convert_admonitions, import_markdown, HARD_BREAK};
pub use schemes::{export_with_handlers, import_with_handlers, ImportReport};
pub use syntax::{md_syntax, MarkWriter, MdSyntax};

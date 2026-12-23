//! The HTML exporter: our block document in, HTML out.
//!
//! Pattern: Adapter (of the `Exporter` target interface) + Builder for its settings. The
//! strategies (`LinkResolver`, `MediaResolver`, `RawHtmlPolicy`) are handed in.

use crate::page::HtmlPage;
use crate::raw::RawHtmlPolicy;
use crate::render::render_blocks;
use crate::resolve::{AsWritten, LinkResolver, LocalMedia, MediaResolver};
use crate::state::Env;
use crate::words::Words;
use fs_kernel_types::{BasicValue, Language, LanguageChain};
use fs_lib_document::{Block, Document, Exporter, NobodySees};

/// Writes HTML. `Default` is the standard: links as written, relative media only, the raw HTML
/// allow-list, English words.
pub struct HtmlExporter {
    links: Box<dyn LinkResolver>,
    media: Box<dyn MediaResolver>,
    raw: RawHtmlPolicy,
    words: Words,
    nobody: NobodySees,
}

impl Default for HtmlExporter {
    fn default() -> Self {
        HtmlExporterBuilder::default().build()
    }
}

/// Builder of an [`HtmlExporter`].
pub struct HtmlExporterBuilder {
    links: Box<dyn LinkResolver>,
    media: Box<dyn MediaResolver>,
    raw: RawHtmlPolicy,
    lang: String,
    nobody: Option<NobodySees>,
}

impl Default for HtmlExporterBuilder {
    fn default() -> Self {
        Self {
            links: Box::new(AsWritten),
            media: Box::new(LocalMedia),
            raw: RawHtmlPolicy::default(),
            lang: "en".into(),
            nobody: None,
        }
    }
}

impl HtmlExporterBuilder {
    /// Where links point.
    #[must_use]
    pub fn links(mut self, r: impl LinkResolver + 'static) -> Self {
        self.links = Box::new(r);
        self
    }
    /// Where images point.
    #[must_use]
    pub fn media(mut self, r: impl MediaResolver + 'static) -> Self {
        self.media = Box::new(r);
        self
    }
    /// What happens to raw HTML.
    #[must_use]
    pub fn raw(mut self, p: RawHtmlPolicy) -> Self {
        self.raw = p;
        self
    }
    /// Language of the generated words (footnote list, task labels).
    #[must_use]
    pub fn lang(mut self, lang: &str) -> Self {
        self.lang = lang.to_string();
        self
    }
    /// The shared words written for a mention (a page never gets names). Without them: the shipped words in the
    /// language of [`Self::lang`].
    #[must_use]
    pub fn mention_words(mut self, nobody: NobodySees) -> Self {
        self.nobody = Some(nobody);
        self
    }
    /// The exporter.
    #[must_use]
    pub fn build(self) -> HtmlExporter {
        let nobody = self.nobody.unwrap_or_else(|| shipped_in(&self.lang));
        HtmlExporter {
            links: self.links,
            media: self.media,
            raw: self.raw,
            words: Words::for_lang(&self.lang),
            nobody,
        }
    }
}

fn shipped_in(lang: &str) -> NobodySees {
    match Language::parse(lang) {
        Ok(l) => NobodySees::default().in_languages(LanguageChain::new(vec![l])),
        Err(_) => NobodySees::default(),
    }
}

impl HtmlExporter {
    /// A document as a page: fragment plus title, headings, used links and media, report.
    #[must_use]
    pub fn render(&self, doc: &Document) -> HtmlPage {
        self.render_blocks(&doc.blocks)
    }
    /// A block sequence as a page.
    #[must_use]
    pub fn render_blocks(&self, blocks: &[Block]) -> HtmlPage {
        let env = Env {
            links: self.links.as_ref(),
            media: self.media.as_ref(),
            raw: self.raw,
            words: self.words,
            nobody: &self.nobody,
        };
        render_blocks(&env, blocks)
    }
}

impl Exporter for HtmlExporter {
    fn export(&self, doc: &Document) -> String {
        self.render(doc).body
    }
    fn export_blocks(&self, blocks: &[Block]) -> String {
        self.render_blocks(blocks).body
    }
}

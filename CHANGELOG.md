# Changelog

## 0.0.2

- Renamed (name wave, stage 2): `fs-document` is now `fs-lib-document`. The version line continues (0.0.1 -> 0.0.2); each old name will get one generated pointer version 0.0.2 that only re-exports the new crate, so old requirements keep working. No code change. Written with AI help (Claude Sonnet 5.5, worker).
- Cut mentions in text, MT-1b (trait review MT-0 applied): the mark kind `Mention` with `MentionValue` (the marked range is the author's alternative text; no name stored), `Inline` (sealed; `Block` and `InlineText` are one) with `replace`, `set_alt`, `remove_mention`, `make_main`, `mention_rows`, `drawn`; a mention is one unit (never typed into, split or shrunk). `InlineText::to_whole`/`from_whole`; `MentionNames`/`NobodySees`; `export_with`; `extract_mentions` (never `LinkRow`s). Every Markdown and HTML export writes mentions as drawn text and drops links to a `freesynergy:` address. BREAKING before the first tag: `MarkKind` and `MarkValue` are `non_exhaustive`, `MdSyntax::Drawn`, `ApplyError::MarkRefused`. New dependency `fs-types` (pinned to an unreviewed revision: move to the tag before landing). Written with AI help (Claude Sonnet 5.5, worker).
- Review fixes MT-1b B1-B3: `MarkSet::add` returns `Result`, `Block::add_mark` is gone (use `Inline::add_mark`, which returns `Result`); `NobodySees::with(hidden, gone)` takes the shared words as data (a gone word may place the alternative text with `{{alt}}`), `Block::for_nobody` takes it, `HtmlExporterBuilder::mention_words`; `KindSpec::inline` replaces the list of kinds an inline text holds. `serde_json` 1.0.157. Written with AI help (Claude Sonnet 5.5, worker).
- Review fix MT-1b M1: `NobodySees::default()` has the shipped words (`hidden`/`deleted`, German `verborgen`/`gelöscht`), so a mention without an alternative text is never written as nothing; `with` replaces them and keeps the shipped word for an empty one; an HTML page without `mention_words` uses them in its own language. Written with AI help (Claude Sonnet 5.5, worker).

## 0.0.1 (not tagged)

- First import from the program repository `fs-texts` (branch `unreviewed/text-site2`, head `f28ec144`): the document library (was `fs-texts`), the HTML output (was `fs-text-html`) and the site builder (was `fs-text-site`, binary `fs-site`). Code moved, not rewritten; renamed only.

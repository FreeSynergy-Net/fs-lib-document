# Changelog

## Unreleased

- INTERFACES ONLY (cut mentions in text, MT-1b; bodies are `todo!()`): module `inline` with the trait `Inline` (one paragraph: text and marks; `Block` is one), `InlineText`, `MentionValue`, `Rank`, `MentionRow`, `MentionNames`. The mention is NOT yet a mark: `MarkKind` and `MarkValue` are exhaustive public enums, a new variant breaks (open for the trait review). New dependency `fs-types`. Written with AI help (Claude Sonnet 5.5, worker).

## 0.0.1 (not tagged)

- First import from the program repository `fs-texts` (branch `unreviewed/text-site2`, head `f28ec144`): the document library (was `fs-texts`), the HTML output (was `fs-text-html`) and the site builder (was `fs-text-site`, binary `fs-site`). Code moved, not rewritten; renamed only.

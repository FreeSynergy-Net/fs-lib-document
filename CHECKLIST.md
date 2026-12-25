# Open work – fs-lib-document

Open items for this repo. Done = tick the line in the same commit that does the work.

- [ ] 21.12. Add a checklist file · No CHECKLIST.md on origin
- [ ] 21.12. Block and mark kinds as objects in the document library · one object per kind (word, check, text form, component); tables, images and embeds stop falling into a raw kind
- [ ] 21.12. Can the link target become a record address without breaking wiki links · unverified; the plan keeps the old link value and adds the mention value beside it
- [ ] 21.12. Can the mark kind be added without touching every match · unverified whether the mark enum takes a new kind by its registry alone
- [ ] 21.12. Choose the document library · The external markdown library loses data on round trips (links, code blocks, front matter, tables, styles, quotes); decide whether to use it at all or keep our own reader, which keeps the source text (decision needed)
- [ ] 21.12. Document marks, blocks, containers and media types grow · the look (Word and ODT formatting) needs underline, colour and similar marks; the media-type list is an allow-list and security relevant; decision together with the texts cut (decision needed)
- [ ] 21.12. Document media types as data · seventeen types, six functions and an allow list; security-relevant (what passes through); together with the HTML filter card
- [ ] 21.12. Empty fenced block gains a blank line · Two blocks in two files gain an empty line on write
- [ ] 21.12. Enum match candidates to objects · 9 kind-A; inline marks, block kinds, media types, container kinds, document operations
- [ ] 21.12. HTML export drops comments silently · Comments are removed without a report by design; decide whether that is acceptable (decision needed)
- [ ] 21.12. List indentation rewritten for mkdocs · Continuation lines are re-indented from four to two spaces; mkdocs expects four and its rendering was not checked
- [ ] 21.12. Look of ODT and DOCX files not kept by the external library · Styles such as colour, size, font and alignment are lost; the project rule keeps the look in the same model, so a style layer is needed (decision needed)
- [ ] 21.12. Loro (merge library) later for merges · the merge library stays a later depth step; the history move keeps its current form
- [ ] 21.12. Markdown format package · The first format package (fs-format-markdown) takes the importer and exporter of the document library as its inner library, runs sealed; the proof that the star model works
- [ ] 21.12. Mention as a kind of link mark · a mention is a mark kind of the text model whose target is a record address and whose marked range is the alternative text, so the mention never splits while typing
- [ ] 21.12. Move the document copy into the texts program · the texts program must drop its own copy of the document crate and use the registry version; the alias stays only in the legacy program that goes away
- [ ] 21.12. No ODT or DOCX reading or writing · The library offers neither reading nor writing for ODT or DOCX; needed to read Word and ODF and to write ODF
- [ ] 21.12. Own writer widens tables with extra cells · In canonical mode a table row with extra cells widens the table, code spans split and backticks are escaped; no report fires
- [ ] 21.12. PDF writing beyond the pdfcraft crate · Candidates lopdf, hayro and krilla; PDF/A (the archive form of PDF) is open
- [x] 2026-12-23 Rename fs-document to fs-lib-document · Rename document, html and site crates to the lib prefix
- [ ] 21.12. Smart quotes change German text in the external library · Quote characters in German text change on write
- [ ] 21.12. Text block kinds belong to the texts cut · block kinds of a document are the texts module's; handled with the texts bundles
- [ ] 21.12. Text probe (ferrodoc) round trip for the texts cut · probe verdict YES for the structure, NO as carrier of the look; the adapter is not built (started)
- [ ] 21.12. Unchecked document library areas · Hostile input, huge files, element-level loss in HTML output, library tests and a visual check of written ODT were not done
- [ ] 21.12. Wiki missing pieces · commands, page-tree row form, search-hit view, backlinks computation, two sources in one window
- [ ] 21.12. Document library blocker: CI program-code check red · Repo counted as a program by the legacy program-code list (252 files, 26023 lines; red before the 300-line split too); branch mt-1-interfaces (2c8af494) · proposed repo: fs-lib-document

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### New programs (composed of modules)
- [ ] Verify which EN 16931 edition and which UBL and ZUGFeRD versions apply; the e-invoice standard is not documented yet.
- [ ] Decide: build a Windows variant of the fs-document open path, or honestly limit fs-site builds and tests to Unix.

### Up front (8e, 02.12.)
- [ ] Fix the blocker in fs-lib-document unreviewed/mt-1-interfaces: the program-code CI job counts the repo as a program and goes red.
- [ ] 25.12.2026 (document lane) The block fingerprint is the provisional `CanonicalJson`; swap it for the one canonical-bytes digest of the object contract (`block_digest` over id, kind, text and attributes; each mark as the attribute `mark:<id>`, each own attribute as `attr:<name>`) as soon as that digest is published: one `impl` of `BlockFingerprint`, no second copy of the definition.
- [ ] 25.12.2026 (document lane) The call mark: the decision is that an inline reference is a CALL of a module word (command key, typed parameters, optional pin, label), the mention being the case `display word of object X`; the flat form `fs:<key>?...` and the host table exist, the stored mark for a general call (and the rows: the reader not the author, a hidden target neutral, an outside word is a load button, an inline action is a button that runs only on a person's click) does not. Also open: the `Value` mark types beyond date, datetime, integer and duration (an amount with a currency), the contract read word that resolves a reference to a chip (module side), backlinks over the object-reference parameters, and the rename of the registry word type `RelativeTo` of the kernel types to a role word.
- [ ] 25.12.2026 (document lane, cards of the review of the lift, value and scheme stack; items 1, 2, 4 and 5 are done in the handler head) 3. Delete the read of the old name `relativeTo` in the whole value (`inline/whole.rs`) as soon as no stored value has it (count 0). 6. The fingerprint text names the block kind, but `CanonicalJson` hashes id, text, attributes and marks: check that the kind is in the attributes before the digest of the object contract replaces it.
- [ ] 25.12.2026 (document lane, the one-registry requirement of the user, 25.12.) frontend descriptions, program descriptions, texts and workflows use ONLY the registered `fs:` command words (one registry, one grammar); a frontend action is a word with no parallel action name; an unowned word is an error; the action list of a frontend is taken from the same registry. This library only ANSWERS: `Handlers::is_registered(key)` and `Handlers::keys()` are the stable API for the checkers (kept as they are); the checkers of the descriptions belong to the tool lint family, not to this library.
- [ ] 25.12. Media-type table as data: `fs-document-html/src/pass/media.rs` (`MediaType::from_extension`, `mime`, `is_active`) is a 17-arm `match` on extension strings plus two more matches over the same set. The distinction (extension -> media type -> active content yes/no) belongs to ONE table that is data (the format directory's media types, `fs-lib-formats` / the format family), read by every consumer; the code keeps only the lookup. The same table answers `is_active` (script-bearing types) as a field, so a new type is a data line, not an edit in three matches. Moves with the `Format` trait move (the two trait files of this lib and this table move together); no second copy stays here (no shim).
- [ ] 25.12. Text marks as operation objects (object-layer step 4): `MarkKind` is named in more than 20 non-test files of this lib alone (more in the texts store and the components); a mark becomes an object that carries its own HTML/CommonMark rendering and its own merge rule, so a new mark is a new object and the sites ask the object. Card for the day the operation object exists; nothing to build here before it. Same direction as blocks as contained objects (the block head of the object kernel).

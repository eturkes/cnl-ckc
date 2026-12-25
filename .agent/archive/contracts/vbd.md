# vbd — a review decision binds the passage, the ACE + the meanings of its words; the clauses bind through certification (contract)

Row: `.agent/deferred.md` "Review custody decoupling". Kernel unit (custody digests, tier core): consultant-49 before code, a diff-blind `tester`.

User ruling (AskUserQuestion, option "Passage + ACE, build now (Recommended)"): "A decision stays valid until the passage, its coverage entry, the ACE or the table meaning of one of its words changes. I build this in this session, with the custody proofs, so your review starts with the new form." Picked over the same after the release + over keeping the Prolog in it.

## Before

- `review_sha256` = sha256 of `bundle v2 <docid>` + the digests of the ACE bytes, the coverage row, the region payload + the document's clause lines (`check::semantic_input` = the compiled file without comments, directives + the document record). Every emitter or schema revision changes the clauses of each document it touches → its decisions read outdated, although passage + ACE stand (the ID2 migration: 492 of 492 digests changed, 0 ACE bytes).
- Consumers of the digest: `audit/review-manifest.tsv` (six columns; `ckc review-manifest`, compared by `ckc check`), a ledger row's `review_sha256` (label classes, custody at the recorded commit), the page's hidden field + the POST guard, `ckc dist build`'s labels.
- What ties the clauses to the ACE without it: `ckc check` recompiles each document + compares bytes; `ckc certify` proves the committed clauses against the parse of the committed ACE; a release runs both.
- The clauses also carried, unnamed, what the guideline's word table (`vocabulary.tsv`) makes of the document's words: a row that types `typically` as another class changes clauses alone. The page explains such words to the reviewer (`In this guideline, the compiler reads X as Y.`) + shows the notice of a superseded document from the same table.

## Laws

- L1 Bundle v3: `review_sha256` = sha256 of
  `bundle v3 <docid> LF ace <sha> LF coverage <sha> LF payload <sha> LF words <sha> LF`. The first three components as before; `words` = sha256 of `word_rows(table, docid, ace)`. No component reads a compiled file.
- L2 `word_rows(table, docid, ace)` = the lines of the guideline's `vocabulary.tsv` (absent file = no bytes) that are the document's own, sorted bytewise + joined by LF (a row that only moves in the file changes nothing; the header line is no row):
  - a `supersession` row whose second field = the docid: its date + source = the page's notice, which the reviewer reads (MAIN ruling beside the user's list of words: no word of the text, but shown content);
  - never a `superseded` row (it names a passage without a document);
  - any other row whose word the ACE spells; a `spacing` or `window` row (a preposition + its frame noun) needs both.
- L3 `the ACE spells w`: a form of w stands on its own in it, ASCII case aside. The forms = w, w + `s`, w + `es`, w with a final `y` → `ies` (`ui::verb_forms`, the forms the reading words use). It stands on its own where no word of the pages runs across its ends: a byte before it that is a letter or digit, or a hyphen after one, or a continuation behind it (`ui::token_end`: a letter or digit, or a hyphen before one) → no. So both words of consultant-49's probes count: `likely--now` spells `likely` (the page's button) + `likely--now` (the word the compiler typed), `likely_now` spells `likely_now` + `likely`; `opioid-therapy` does not spell `opioid`. Total over all bytes: a line that is not three tab-separated fields, a comment line + an unterminated last line are no rows; an unknown kind or an empty lemma counts here as any other row, but the grammar refuses such a table in `ckc check` + the pages, so no digest over it is ever pinned or shown.
- L4 For the words of L3 the set is a superset of what the page explains (each reading word's row; the notice's row) + of the rows that typed a clause of the document, for regular spellings; the guard that the scope pair puts on every recommendation of the guideline is no meaning of the document's words. It claims no more: a word whose surface the lexicon maps irregularly to a table lemma is not found; the corpus test P5 shows that no committed document has one.
- L5 Manifest: six columns, the fifth = `word_rows_sha256`; second header line `# bundle v3; …` as before otherwise. Grammar + first-violation order unchanged, `manifest row <n> word_rows_sha256` in place of `semantic_clause_sha256`.
- L6 `check::semantic_input` + its spec helpers, kernel module (`k4_semantic`), binding `check_semantic_input` + shell calls go: nothing else reads them. Named widening: custody reads no compiled file, so `ckc review-manifest` + a posted decision no longer refuse for a malformed one (final newline, line shape, not one document record, no UTF-8); the page shows such a file today already, + `ckc check` still refuses it (`ckc v1 check`'s codec, the recompilation), with another first line. The table: absent → no rows; a symlink, a directory or an unreadable file → the derivation fails in both derives (`ckc check`, the pages'), current + historical.
- L7 Two sentences of the pages name the wider cause: "The document, its source or the meaning of one of its words changed after the last decision. No recorded decision applies to the version shown here." + (409) "The document, its source or the meaning of one of its words changed after this page was loaded. The decision was not recorded. Open the document page again and check the current version."; today's say "The document or its source changed …", which a reviewer of an edited table row cannot match to what the page shows. Classes, guard order, custody at the recorded commit, ledger grammar, all other copy: unchanged; the attested digest at a commit = bundle v3 over that commit's tree. The page keeps its section of compiled Prolog.
- L8 No row under bundle v2 exists on a branch (0 committed ledgers under `guidelines/`; the closed line `kb-2026-10-29` recorded none) → no reader of v2 rows, no migration. The rehearsal of a release merge (`.agent/archive/rehearsals/release-merge.py`) records decisions at its cut → its cut = a commit with bundle v3.

## Predicates

- P1 A revision that changes compiled files alone (every `pl/*.pl` of a reviewed guideline rewritten: another clause order, a schema identifier; for the labels of the archive a variation that keeps the identifier) leaves `audit/review-manifest.tsv` byte-identical + every decision in its class: `ckc review-manifest`, the adjudication meter, the page's tally, the archive's labels.
- P2 Exactly these edits outdate a document's decisions: a byte of its ACE, its coverage row, its passage, a row of `word_rows`; a row that its ACE does not spell, a row of another document's supersession, a `superseded` row, a row moved in the file, the lexicon, the alignment file + another document's files do not.
- P3 The POST guard records a decision after a compile-only commit between page + post when the posted commit + digest agree; it answers 409 when the ACE, the passage or an own word row changed.
- P4 `ckc check` refuses a stale manifest (header v2, a wrong `words` digest) by its byte comparison; `ckc ledger-validate` names the column.
- P5 Over the committed CDC corpus: each reading word that a page shows + each typed fact of a compiled document (grade, preference, qualifier, exclusion, time annotation kinds that a table row names) has its own row in the document's `word_rows` (consultant-49 over 494 documents: 393 shown + 492 typed pairs, 0 misses). Probes: the two spellings of L3, each with the row changed → the digest changes.
- P6 Spec lines fall (`semantic_input` + helpers out, `word_rows` in); 0 new escape sites but the literals' own; `verify` 0 errors.
- P7 Texts: README, REFERENCE (Audit story, Reviewer interface, Operating, Releasing), `ui.md`, `queries.md`, `compiler.md`, `ops.md`, the archive's README (labels + a certify line) state what a decision covers + that the Prolog is covered by certification.

## Out

- A decision that also covers the lexicon (a surface → lemma map change alters clauses under an unchanged ACE): the ruling's list leaves it out; certification binds the clauses to the ACE under the committed lexicon.
- Showing time words' meanings on the pages (ruled out by Decisions `Review UI`).

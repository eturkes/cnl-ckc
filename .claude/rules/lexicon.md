---
paths:
  - "vendor/clex/**"
  - "guidelines/*/lexicon.ulex"
  - "guidelines/*/audit/lexicon-shadow.tsv"
---

# Lexicon law

- Clex = `vendor/clex/clex_lexicon.pl` (97,527 facts, verbatim upstream pin 20960a5c; `Pristine: yes` PROVENANCE class → fork-notice gate verifies MANIFEST.sha256 digests + zero notices instead of git log). The `ckc` stage (`rust/ckc/src/check/front.rs`) overlays it onto the staged demo `prolog/lexicon/clex_lexicon.pl` → every parse (corpus + tests/red) reads full Clex; `build_stage` qcompiles it there once per stage with `clex.pl`'s load options, so every per-document process loads the `.qlf` (0.10 s vs 1.24 s from source; all 97,527 clauses identical in order); a qcompile run that prints anything fails the stage, since per-document runs no longer see a malformed lexicon (contract qlf; firing = `cli.rs` `a_malformed_clex_stops_the_stage`); vendor/ape's 8-fact demo file = dead at runtime, kept to avoid churning its fork notice.
- Clex is authoritative for the words it provides: a ulex entry duplicating one byte-for-byte rejects (`lexicon-redundant`; normalization = strip quotes, spaces, tabs, final dot). The same normalization pins ulex-internal duplicates (`lexicon-duplicate`). Ulex lookup MERGES with clex per category (lexicon_interface.pl falls through; no suppression) → a ulex entry sharing a surface with any non-byte-identical clex fact rejects (`lexicon-shadow`) unless `guidelines/<id>/audit/lexicon-shadow.tsv` rules that exact ulex-entry × sorted `+`-joined clex-reading-set pair (pinned header `ulex_entry	clex_entries	ruling`; stale/dup/malformed rows reject `lexicon-shadow(-file)`; re-pinning Clex upstream re-opens rulings by design). A new shadow → `ckc check` names the ulex entry + its clex readings; rule it with one row in that file.
- A `lexicon.ulex` line = one fact `kind(atom, atom, …).` (contract `.agent/archive/contracts/rvk.md` C1): atoms bare, or quoted without a quote, backslash, comma, parenthesis, blank, control byte or byte 0xC2 inside, spaces + tabs alone around them; the surface + the lemma are read as atoms, so a quoted spelling meets the same laws as a bare one; another line → `lexicon-entry`. The law binds the committed lexicons that `ckc check` reads, the fork's own reader takes any Prolog fact.
- A proper name as an argument is refused (`unresolved_argument(named(…))`; red probe `unsupported--named-argument`) → no `pn_sg` row serves a document.
- Any `lexicon.ulex` byte change rewrites the ulex digest in every `guideline_document/4` record → recompile the whole corpus.

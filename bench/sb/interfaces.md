# Benchmark instances (contract `sb` D2–D5; written by `ckc bench gen`, read by `ckc bench run`, `cold` + `tools/sb-run-manifest`)

All text UTF-8, LF; ground terms in the canonical v1 writer's spelling (`ckc_kernel::contract` reader/writer; the fork's `render_term_line`).

## Composition
- `<dir>/composition.tsv`: one path per line = load order (documents, then the patient world); one canonical document per file (generated copies under `copies/<NNNN>/<docid>.pl`, never concatenated: each file passes `contract::v1_check` on its own); a relative path resolves against the repository root every tool takes as an explicit argument (`--root`), never the working directory. `guidelines/schema.pl` is not listed (built-ins load engine-side) but is pinned by the identity below. Comment lines `#`.
- Composition identity = sha256 over the framed records `schema\0<len>\0<sha256(guidelines/schema.pl)>\n`, then per listed file in order `file\0<path as listed>\0<len>\0<sha256(bytes)>\n` (len = decimal byte count).
- `<dir>/manifest.tsv`: `key\tvalue` rows — family, scale point, G, k, transform version, generator commit, input sha256 per source document, seed, patient profile id, expected-output sha256 (q-all), annex param ids.
- `<dir>/queries/q-all.txt` = the one line `sb1-q-all 0`; its answer = one line per should/must/may context `box(C,O,[P1,…,Pn]).` (Pi = every model literal whose first argument is C, standard order; a nested box = its own line), lines in standard order of terms, canonical spelling. `q-one.pl.in` + `q-patient.pl.in` (`.in`: tracked Prolog outside the inventory) = `ckc v1` question files (canonical query wrapper; answers in the answers-file format).

## Generator (`ckc bench gen`)
- `ckc bench gen <F1a|F1b|F2|…> <1|2|4|10|100> --root <repo> --patient <compiled .pl> --out <rust/target/bench/…> [--documents <dir>] [--annex <dir>] [--queries <dir>] [--expected <file>] [--seed <u64>]`; parses documents with a shell-side reader over the canonical v1 text, validated by `contract::v1_check` + a byte-identical re-render (no kernel API change); missing frozen queries = a reported missing input, never invented.

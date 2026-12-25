# cmb — what a combination of guidelines owes its consumer (contract)

Row: `.agent/deferred.md` "Combination contract" (scale review item 5). Tier: shell (every verdict on the clauses stays the kernel's; the two text scans report, they accept nothing). No `ckc-spec`, `ckc-kernel`, corpus or page byte.

A composition = documents + at most one patient's facts. Per-guideline green says nothing about a union: a fact of one guideline defeats another's `does not provably`, a rule of one builds an entity that another's condition reads, two rules close a loop. A consumer picks its documents → the checks run over ITS set.

## Design

- D1 Two stages. Per document set, before any patient: `ckc v1 combination-check <manifest>`. Per patient: `ckc v1 model` over the set + the patient's facts (it admits the facts + runs the static gate itself). The patient stays out of the first stage: an exclusion or a contraindication that holds for the patient defeats the obligations by design.
- D2 `combination-check` runs four checks over the manifest (aggregate grammar, real payloads) + prints one line per result, in this order: `recursion` (kernel `v1_recursion_check`), `aggregate` (kernel `v1_aggregate_check`), `formula-cycles` (`check/cycle.rs` `scan`), `derived-entities` (`check/derived.rs`). Every check runs whatever the others say.
- D3 Verdict words: `ok` | `refused` (`recursion` alone: `ckc v1 model` refuses the same set for every patient) | `found` (a report: the union changes what one guideline states alone; the reader decides, because negation as failure makes some of these correct). Exit: 0 = every line `ok`; 1 = a `refused` or `found` line; 2 = an unusable input (manifest, document, payload), stdout empty, stderr = the first diagnostic.
- D4 `derived-entities` over groups: a document's group = its `pl/` directory's parent (else its own directory). A producer row of `<group>/audit/derived-entities.tsv` rules the readers of that group; every other (entity, reader group) = one `found` line with the number of reading documents. A table's own faults (row shape, a row that names no flagged entity) stay `ckc check`'s.
- D5 Payloads: `ckc obligations <guideline-id> <dir>` compiles each document's proof payload into a new or empty directory + writes `<dir>/manifest` (its rows name the committed `pl/` files) → manifests of several guidelines concatenate.
- D6 A legitimately red union: reported, never waived in a file; whether the repository's gate demands a green union of its own guidelines = the user's ruling.

## Predicates

- P1 Fixtures `tests/combination/<case>/<guideline>/`: each guideline alone compiles + gives 4 `ok` lines, rc 0; the union gives the case's pinned stdout:
  `defeat` (a fact defeats a `does not provably`) → aggregate found; `entity` (a rule builds what a condition reads) → derived-entities found; `formula` (a formula's result feeds its own condition through the other guideline) → recursion refused `growth_cycle` + formula-cycles found; `loop` (a loop through a negation) → recursion refused `negative_cycle`; green: `apart` (no shared noun), `scope` (an exclusion of one guideline beside a should condition of the other, the retired `scope_condition` refusal).
- P2 The report does not depend on the manifest's order beyond the order of its lines, + beyond the aggregate's lines where a search meets a bound: the engine tries clauses in the manifest's order (contract `agg`).
- P3 A ruled row silences the readers of its own group alone.
- P4 Unusable inputs → rc 2, stdout empty: a missing file, a non-canonical document, a truncated payload, a document named twice.
- P5 `ckc obligations`: `aggregate-check` over its manifest = `ckc check`'s obligation count; a non-empty target, an unknown guideline → refused; the committed files untouched.
- P6 CDC alone → rc 0 (measured once, not a gate step: `ckc check guideline` holds the same four checks).
- P7 REFERENCE § Combining guidelines states D1–D4 + the commands; its example runs as published.

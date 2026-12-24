# agg — `ckc v1 aggregate-check` names every failed obligation (contract)

Row: `.agent/deferred.md` "Aggregate check names one failed obligation" (find of unit cmb).

Defect: the check stops at the first obligation that does not hold (`ckc-spec/src/replay.rs` `first_unproved`). In a combination of guidelines one correct defeat (negation as failure over another guideline's fact) hides every other one from `ckc v1 combination-check`, whose reader must judge each of them.

## Tier

`kernel`: `replay.rs` (trusted spec), `k2_aggregate.rs` + `k2_impl.rs` (proofs), `check/combination.rs` (shell). Consultant before code, blind tester after the seed.

## Design

- D1 Spec: `unproved(db, obs)` = the obligations, in composition order (manifest rows, then the payload's lines), whose heads `heads_proved` rejects under their own witness facts = `obs.filter(…)`; it replaces `first_unproved`. `agg_body`: none → today's meter; else rc 1, empty stdout, stderr = one line `ace_to_pl_error(proof,obligation_failed(<docid>,<sentence>,variant(<k>))).` per element of `unproved`, in its order. One failed obligation → today's bytes. Every earlier stage (manifest, load, document records, payload grammar, empty obligation, keys, coverage) keeps its one line + its place before the replay.
- D2 Kernel: the replay loop runs over every obligation with the one clause index of today, collects the failed ones, then prints their lines. No other binding changes; the precondition of `v1_aggregate_check` stays.
- D3 Shell: `combination-check` prints one `aggregate found obligation_failed(…)` line per kernel line, in the same order; rc as today (exact (rc, stdout, stderr) pinned); a stderr that is no whole sequence of such lines = an input no check can read, as today. `ckc check` + `ckc compile` relay the kernel's stderr whole, as today. `ckc certify` keeps its reason text = the stderr without its last newline.
- D4 Time: a green composition costs what it costs today. A red one now replays every obligation. The bounds (depth 4000, 1,000,000 inferences) hold per head, + an obligation stops at its first unproved head: a failure by a missing fact costs its search, a failure by a bound ~1 CPU second (measured on a two-document loop), so a loop that every obligation of CDC (1,821, 17,924 heads) reaches = ~35 CPU minutes. No cap: a cap would leave a failed obligation unnamed. A loop is the static gate's finding: `ckc check` reports `recursion-check` ahead of the two aggregate runs, so their wall-clock limit (900 s) never hides it.
- D5 REFERENCE § proof obligations (its sentence "Co-loading therefore cannot break a document's derivations" contradicts the defeat that the replay exists to find) + § Combining guidelines: every failed obligation, one line each; a line says that the bounded replay failed, not that the statement is false. An obligation's result depends on the clause order (a bound), so two orders of a manifest can report different sets.

## Predicates

- P1 `just verify` 0 errors, no new trusted token; the spec's trusted lines do not grow.
- P2 A union with three defeats, two of them in one document (new case `tests/combination/defeats`), reports all three through `combination-check` + `aggregate-check`; the documents that hold them swapped in the manifest → the lines swapped, each order's exact report pinned.
- P3 Every pinned expectation of the suites that reach the command stays byte-identical (`v1_suite`, `cli`, `cs0_acceptance`, `cs1_acceptance`, `da1_acceptance`, `c1_codec`, `cix_cli`, `kca_acceptance`, `combination`), + CDC's green aggregate line.
- P4 Generated compositions: the stderr of the whole = in order, the lines of the obligations that fail alone, where alone = the same documents in the same order + the same keys, every other obligation's heads replaced by one fact that holds (`guideline_schema_version(2)`); a mix of holds + failures in every position (first, last, adjacent, all, none); several obligations per document, several documents per manifest, a failure by a bound.
- P5 A composition with a stage fault (keys, coverage, empty obligation) + failing obligations prints the stage's line alone.
- P6 A guideline whose clauses loop: `ckc check guideline` reports the static gate's refusal. Time of a red run: a union with every obligation failing at a bound, against its green twin, reported in the commit.

## Out of scope

Naming the rule that defeats an obligation; a policy for red unions in the repository gate (user's ruling); `recursion-check` + the static gate, which keep their first witness.

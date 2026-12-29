# Contract wdt — the whole-denial theorem

Tier: kernel (proof + theorem vocabulary; no executable line, no emitted byte changes). Source: `.agent/deferred.md` "Whole-denial coverage as a theorem"; the claim = contract `den` D5. Gate = `just ci wdt`.

## Before

Contract `den` D5 (a condition whose goals on a denied box all hold meets every record of that box) = argued in the contract, attacked by a `consultant`, tested against an independent bijection oracle (`den_acceptance` P2, P8). The kernel proves the extent + the refusal equal to `emit::extents` + `emit::coinciding`; nothing ties those two spec functions to the claim they exist for, so a refusal weakened in spec + kernel + compiler together stays green everywhere but in those suites.

## Law

- W1 Statement = `contract.rs` `whole_denial`, vocabulary = `ckc-spec/src/denial.rs`: for an antecedent scope `items` that `extents` admits (→ `out`), a denied box `b` of it, the rule's body `goals = expand(compared(pre + out + post, cb), map, sko)` (`pre`, `post` = the antecedent's other scopes: a disjunction's shared part + arm are flattened apart, `emit::split_variants`), a valuation `th` + an interpretation `i` in which every positive goal of the body holds: every record `r` that stands directly in the stated box `apply(b, th)` is met by a goal on b itself: equal to one of its instances, or the noun record of a thing measured in time whose amount goal reads the same thing (nt1 D3: a bounded time quantity asks for no noun).
- W2 Premises on the stated box (D5 a + b) = `stated_box`: its records = a finite set; no more of them than the extent it states (duplicate heads of one statement only lower the count: `likely likely` states 6 over 5 records); `coherent`: a thing has at most one noun with its class, one amount, one unit record, an event at most one verb + one referent a place, an amount never stands without its noun, a unit record stands exactly at the nouns of `units` = the composition's time units. Measured: all 190 denied boxes that CDC's 494 documents state are coherent, records = extent.
- W3 Premises on the condition = `denied_condition`: words are ground, no functor of a later pass, a unit word names the unit of a thing of the same box, a thing of a time noun carries its unit record in its box, only such a thing is compared across units. Reserved names = kept out by `project`; the rest = what `annotate` writes over a DRS of APE (one object condition a referent, atoms for words) under a table whose units = `units`: listed as premises, not proven. Each is needed: without ground words, or with two unit records on one thing, the claim is false (consultant-53).
- W4 Proof = `ckc-kernel/src/m6_whole.rs`: each item that stands in b meets as many records as `extent` counts for it; two items that met one record would coincide, which the refusal excludes; so the condition meets extent(b) distinct records of a box that holds at most that many.
- W5 Outside the claim: a formula rule (`free_items` changes objects in `actual` alone, never in a box); the bounds' own truth (`guideline_satisfies` goals hold by premise); nested even boxes (den D5: containment); an obligation's witness facts, which omit a converted quantity's noun + so state no coherent box; a composition whose documents read one noun as a time unit in one table + as a plain noun in another (no `units` meets W2 + W3; `.agent/deferred.md` "Unit tables of a composition"); fidelity of the ACE.

## Predicates

- P1 `just verify` green with `whole_denial` in the workspace, no escape token.
- P2 Plants = `.agent/archive/scans/denial-plants.py`: each weakening of `emit.rs` reds `m6_whole`, the unplanted copy = green: (a) `things_apart` without its bounded-time exception; (b) bounded things told apart by comparison + count; (c) `events_apart` true on two verbs of different arity; (d) `coincide` false on two equal operators; (e) `extents` that skips the refusal; (f) `records` counting an object three times (an undercount leaves the theorem true: the premise then excludes the box). Each has a countermodel (consultant-53), so the red = a false theorem, not a lost proof.
- P3 Nothing else moves: `guidelines/`, `tests/`, the compiler, every `ckc` output byte-identical (no executable line in the diff).

## Rulings

- No `tester` (ruling on `rust.md` Kernel unit flow): the unit ships no executable line, so no suite could observe it; its red inputs = P2. `consultant-53` = the reader of the statement.

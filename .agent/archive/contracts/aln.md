# aln — alignment tables on a bounded stack (contract)

Row: `.agent/deferred.md` "Alignment split recursion". Tier: `kernel` (`ckc-kernel` `align_impl` + `resolve_data`; one shell constant). No `ckc-spec`, codec, page or corpus byte changes.

Defect: every exec function that walks an alignment table recurses once per element: `split_at_seps` per character; `rows_scan`, `contains_group`, `all_groups_in`, `insert_raw`, `sort_raw`, `copy_raw_spans`, `group_order`, `group_index`, `to_out_spans`, `insert_out`, `sort_out` per row; in the drafting path (`ckc align`) `resolve_data`'s `nth` per character of the text, `chars_le_exec` per character of a span, `group_list_exec` + `side` per row. The stack a table needs grows with its length: ~170 B a character; the 8 MiB main thread stops near 49K characters, a 64 MiB connection thread near 390K.

## Predicates

- P1 bounded stack: no exec function of the two modules recurses over a table, a text or a list of rows or spans (`decimal_cmp` included: a group number has no digit bound; `decimal_chars` stays: it prints a `usize`, <= 20 digits).
- P2 same function: every converted function keeps its `requires` + `ensures` byte for byte; the spec functions, `contract.rs` + the trusted surface stay (`trust spec=` unchanged); `just verify` 0 errors, 0 warnings.
- P3 acceptance: under `ulimit -s 2048`, over a repository whose one document carries a valid table, `ckc ui request GET` answers HTTP 200 (its rc is 0 on a 500 too) for the site root + the document page, the page holding the marks of the table's spans, and `ckc align-check` answers rc 0 with the exact model — (a) 200,000 characters in 2 rows (group 0, 99,991 equal letters a side); (b) many rows on one side: 15,000 ACE rows starting [14999, 0..14998] (the last offset first, then ascending: a long insertion without the old cubic case) + one source row, 200,000 characters; (c) 20,000 ACE rows, >= 5,000 of them in distinct groups that the source side also names. Pre-fix (f93485cb7): rc 134 on each at 2 MiB, the split first (176 B a character; `rows_scan` 288 B a row, `group_order` 208 B).
- P4 drafting: under `ulimit -s 2048`, `ckc align` writes the exact table bytes for (a) a short paired draft whose text = one letter 200,000 times with occurrence 200,000 (start 199,999), (b) a paired draft of >= 15,000 rows a side, (c) a paired draft whose group number has 70,000 digits.
- P5 identity: `ckc check`, `ckc ui check`, `align_suite`, `align_probes` + the page goldens unchanged.
- P6 cost: on fixed tables that the pre-fix program also answers (2 rows of 40,000 characters; 2,000 + 8,000 rows a side under an unlimited stack), the median of 5 `ckc align-check` runs is at most 1.2x the pre-fix median; larger sizes are reported alone. Comparisons stay O(rows²) (overlap test, group lookups, insertion).
- P7 shell: `ui/serve.rs` `CONNECTION_STACK` goes (std's 2 MiB default): `ckc ui render` writes the CDC site's 497 pages under `ulimit -s 256`, `ckc ui check` is green under 512; the plants of P3 load under 2048.

## Design

Each right recursion `f(s) = g(s[0]) ⊕ f(s.drop_first())` → a loop over an index with the invariant `f(s) == acc ⊕ f(s.skip(i))` (tail calls: `f(s, a) == f(s.skip(i), a_i)`), one step lemma per spec function where the solver needs it; the sorts run from the last element, inserting into the sorted suffix at the first position whose element is not smaller. Views (`raw_view`, `out_view`, `seqs_view`, `raw_group_values`) keep their definitions.

## Flow

Contract → consultant → kernel (MAIN) → tester (blind: P3 + P4 plants through the public commands; a differential test of `align-check` + `align` against a reference written from `ckc-spec/src/align.rs` alone, over generated tables that name each boundary: insertion first, middle, last + adjacent; first ACE occurrences in another order than the source rows; repeated groups; a violation in the last row alone; two violations in one row, in two rows, a group mismatch beside an overlap, both overlaps (the validator names the source side first, the resolver the ACE side); code points beyond ASCII; empty + trailing fields; group numbers of > 20 digits; an occurrence that is absent; full models, exact error details + exact written bytes compared, an existing target unchanged on a refusal) → gate → row pruned.

## Rulings

- consultant-39 (contract review, base f93485cb7): 6 sound, P6 flawed (no baseline, no noise bound) + the tester's domain missing → both rewritten above; its census of recursive exec functions = 17, all converted; no other table-length recursion in ui, check, k5; equal sort keys are equal values, so tie order is not observable.

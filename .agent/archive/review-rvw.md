# Review ledger — code review of the implementation (RVW)

Target = commit a6468b4d5 (tree 52830aba7668): code, tests, gates, config + docs. This check set stands fixed before the first read. Outside: the fidelity of the corpus's ACE to its passages (the author's review, spec Tasks PR8); security (the `Security review` body; a security defect met here = a finding that MAIN works alone); the frozen bytes of `bench.md` + everything under `.agent/archive/` that no live rule or recipe names.

Readers: `reviewer`s, one slice each, the kernel-tier modules (`sem`, `cust`, `emit`) read twice by two reviewers who do not know of each other; their tables = leads, MAIN's own check decides each row.

Lenses (whole module = the diff; `.agent/law/late.md` `Review` + `Engineering`):
- C correctness: each function read with its callers + callees; the language's classic pitfalls ruled out (Rust: panic on input, lossy cast, overflow, path + symlink + time of check, exit code, timeout + signal, UTF-8; Prolog: unintended unification, cuts, swallowed errors, encoding; shell: quoting, `set -e` + pipefail; JS: async errors, decoding); wrappers route to the wrapped instance; defaults intended; setup + teardown symmetric. Kernel tier also: each spec function says what its requirement means; each binding that the shell calls promises equality with a spec function (no hollow `ensures`).
- K cleanup: existing helpers reused; derivable state computed; near-duplicates merged; dead code removed; independent steps parallel; startup + hot paths lean.
- A altitude: a special case on shared infrastructure → the fix due in the mechanism.
- S claim soundness + gaps between a guarantee + its claim: README, REFERENCE, `--help`, error text, comments, `Artifacts`, rule statements against behavior.
- V verification integrity: each claimed behavior pinned by a check that can fail (seen red or mutation-credited); expected values independent of the implementation; no vacuous pass; skipped, ignored or demoted cases on a ruled `.agent/deferred.md` row.
- F spec fit: behavior against `Intent` + each `Decisions` bullet.
- L conformance: each clause of `CLAUDE.md` + `.claude/rules/*` that binds a tracked file; a clause that a tool can decide → its gate check runs + fires on a planted bad input; none → a finding, fixed by wiring the check. Compound bullet → one sub-row per clause in the reader's table. Process-only, outside the set: claude-1, claude-2, claude-3, claude-4, claude-6, claude-7, claude-8, claude-11, claude-12, claude-13, claude-26, claude-29, claude-30, claude-31, claude-32, claude-33, claude-34, claude-35, claude-36, claude-38, claude-42, compiler-7, compiler-10, corpus-P2, corpus-1, corpus-2, corpus-3, corpus-4, corpus-5, corpus-6, corpus-7, corpus-8, ops-18.

Finding = severity (`blocker` | `major` | `minor`) + `file:line` + proof: a red test on the target (behavior) | anchor bytes that `rg -Fn` matches (text). Fix = the root cause, then a sweep of the class; one scoped commit a class; fast gate before it, full gate green on it. A fix inside `ckc-spec` | `ckc-kernel` beyond comments + dead code → the kernel unit flow of `rust.md`. Verdicts: `open` → `pass` | `fail→fixed <sha>` | `fail→deferred` (blocked on the user or on upstream: a `.agent/deferred.md` row) | `fail→routed` | `info→deferred` | `n/a` (+ reason).

Modules:
- `sem` = what the clauses mean + how questions are answered: `ckc-spec/src/{lib,term,v1text,arith,compare,engine,answers,replay,trace,model,wfm}.rs`; `ckc-kernel/src/{lib,k2_*,k3_*,v1_*,arith_*,compare_*,ord_map,mc_*,wf_*,agg_tests,cix_tests,cix3_tests,kca_tests,kcm_tests}.rs`; their bindings in `contract.rs`; `rust/ckc/prolog/model_producer.pl`; `guidelines/schema.pl`
- `cust` = custody, pages + release: `ckc-spec/src/{check,align,release,ui}.rs`; `ckc-kernel/src/{k4_*,k5_*,align_impl,release_*,resolve_*,ldg_tests,rsm_tests,rsp_tests,vbd_tests}.rs`; their bindings in `contract.rs`; `.agent/archive/generators/**`
- `emit` = ACE → clauses + its certification: `vendor/ape/prolog/ace_to_pl.pl` + the other edited files of the fork; `rust/ckc/prolog/drs_dump.pl`; `ckc-spec/src/{emit,witness,vocabulary}.rs`; `ckc-kernel/src/{m6_*,m7_*}.rs`; their bindings in `contract.rs`
- `check` = `rust/ckc/src/check/**`
- `cli` = `rust/ckc/src/{lib,main,v1_cli,model_cli,align_cli,certify_cli,certify_cases_cli,display,fuzz,trust}.rs`, `rust/trust/**`
- `bench` = `rust/ckc/src/bench/**`, `tools/sb-*`, `bench/sb/**` outside its frozen bytes
- `ui` = `rust/ckc/src/ui/**`, `tools/*.mjs`, `tools/eslint/**`
- `recipes` = `justfile`, `.github/**`, `rust/{verus,tools,kani}.lock`, `rust/deny.toml`, `rust/rust-toolchain.toml`, `rust/**/Cargo.toml`, `rust/.cargo/config.toml`, `rust/kani/**`, `rust/verus-canary/run.sh`, `.gitleaks.toml`, `.trivyignore.yaml`, `.gitignore`, `.gitattributes`
- `harness` = `rust/ckc-kani-harness/**`, `rust/ckc-fuzz/**`, `rust/verus-canary/**`
- `tests-a` = compiler, codec + certification suites: `rust/ckc/tests/{c1_*,s1_*,s2_*,nt1_*,cs0_*,cs1_*,da1_*,da2_*,dc_contract,sup1_*,sgw_*,q13_*,q18_*,root_exact,bf_emission,compiler_guards,certify_one,ws_*,jdg_*,id2_unit,imp_acceptance_{dc,id2,ta,ws}}.rs` + their directories, `tests/{red,green,certify,certify-one,s1-*,s2-*,root-exact,bf,…}`
- `tests-b` = engine, patient-answer + bench suites: `rust/ckc/tests/{v1_suite,cli,cix_cli,kca_*,kcm_*,agg_*,eso_*,consumer_recipe,bf_consumers,pos_property,k3_naf_probe,combination,wf_*,imp_acceptance_model,imp_characterization,sb_oracle,bench_*,readers,display,kani_constants,tf_harness}.rs` + their directories, `support/`, `tests/{v1,queries,cix,combination,consumer,wf-*,…}`
- `tests-c` = gate, custody, page + recipe suites: `rust/ckc/tests/{check_mutants,memo,dist_cases,release_parts,recipes,trust_battery,compendium,align_*,aln_*,ui_*,ur_ui,sup4_ui,n22_*,n23_*,copy_registry,rd_*,rev_k,pdl_*,ldg_*,vbd_*,site_*}.rs` + their directories, `tests/{check-mutants,dist,adjudication,align*,ui,copy,ur-ui,…}`
- `docs` = `README.md`, `docs/**`, `guidelines/*/README.md`, `CITATION.cff`, `NOTICE`, `LICENSE`, `vendor/*/{PROVENANCE,README.md}`
- `agent` = `.agent/{spec.md,spec-lint,deferred.md,queue.md,compendium.*,storage-plan.md}`, `.claude/rules/**`, each script under `.agent/archive/` that a rule or a recipe names as live
- `corpus` = `guidelines/cdc-2022-opioid/**` as data that `ckc check` + `ckc certify` validate

Closed ledgers: `.agent/archive/review-imp.md` (patient-question engine scope: 3 contract `mp` rows, the closing review K-01..K-11, S-01..S-04, G-01..G-04, V-01..V-05, X-01..X-06 + 101 conformance rows; MAIN, the advisor on the security lens; fixes 4af2b5af9, 795a6876b, a7093ff9c, a1fe87152, e1a75f73d, 42dba5fd3), `.agent/archive/review-sc.md` (`.sha256` sidecar on published releases: B-1..B-4, C, CL, A, CS, V, SF, K-1..K-6; reviewer-1 + MAIN, 0 findings), `.agent/archive/review-rev.md` (code review of the implementation for the pre-release + release: 24 baseline + 65 lens × module + 24 spec-fit + 132 conformance rows, reviewer-1..10 + MAIN; fix classes REV-V, C1–C14, D1–D6, T1–T4, S, K), `.agent/archive/review-sup.md` (supersession: consultant + unit reviews SUP1, SUP3, SUP4, visual QA, phase-close lenses A–E, SEC-1..SEC-7), `.agent/archive/review-sec.md` (security review of the release implementation: check set S1–P5 + trace T-M..T-E2), `.agent/archive/review-da.md` (dose-arithmetic: unit reviews DA1, DA2, DA3, phase-close lenses A–E, SEC-1..SEC-7), `.agent/archive/review-cs.md` (condition-scope: unit reviews CS0, CS1, CS2, phase-close lenses CL-A..D, SEC-1..SEC-5, close commit), `.agent/archive/review-nt.md` (numeric-threshold review: C1–C10, S1–S8, G1–G6, V1–V7, K1–K8, N-R1..N-R9, SEC-1..SEC-7), `.agent/archive/review-eso.md` (eso closing review E-01..E-11), `.agent/archive/review-implement.md` (M5 review R-01..R-14, IMPLEMENT close S-01..S-10, U2 C-01..C-04, M5.5 close U5-01..U5-05 — every row adjudicated).

### Baseline

| id | check | verdict | evidence |
|---|---|---|---|
| B-0 | the full gate on the target commit: every step green (`ops.md` CI gate: a run on that commit = its gate record) | pass | CI run 51793754595 on the target: jobs rust, verify, guideline, combination green |
| B-1 | `ckc ui serve` in a scratch clone: sign-in from the printed address, index, guideline, document, records pages, one decision posted from a real browser → its ledger row, a stale form refused, each page kind screenshotted at desktop + phone width + inspected, stop → the port refuses | fail→fixed 4a44bea2b | a scratch clone served + driven from a real browser: sign-in, index, guideline, document, records; one decision → its ledger row; a form made stale by a commit → the Conflict page, ledger unchanged; each page kind at 1280 + 390 px inspected; stopped → the port refuses. Finding (minor): the terminal gave no cause for a "Server error" page |
| B-2 | `ckc ui render <out>` twice: rc 0, one page per route, byte-identical | pass | 503 files = 497 pages, `diff -r` empty |
| B-3 | `ckc ui check` rc 0 + `just mobile` | pass | `ckc ui check` rc 0; `just mobile` = job rust of B-0 |
| B-4 | `ckc ui request GET` guideline + document → the rendered page's bytes; a wrong path, a wrong method + a `POST` without its token → their documented answers | pass | bodies equal the rendered pages; wrong path, wrong method, `POST` without a token refused |
| B-5 | `ckc compile <id>` (scratch clone): rc 0, `guidelines/` byte-identical | pass | job guideline of B-0 |
| B-6 | `ckc queries <id>` (scratch clone): rc 0, byte-identical | pass | job guideline of B-0 |
| B-7 | `ckc check` rc 0 + every meter; `just guideline <id>`, `just combination <id>`, `just ci-shards` | pass | jobs guideline + combination of B-0 |
| B-8 | `ckc align <id> <docid>` over a committed document's own rows: rc 0, its committed file | pass | 482 of 494 committed alignments re-authored to their own bytes; 11 hold a span that the probe cannot write as an occurrence row, 1 left out |
| B-9 | `ckc review-manifest <id>`: rc 0, digests = what the pages show + the ledger holds | pass | 494 documents, tree unchanged |
| B-10 | `ckc release-manifest` + `just amend-manifest` on the clean commit: no change | pass | tree unchanged |
| B-11 | `ckc dist build <dest>` twice + `just release-kb <identifier> <dest>`: rc 0, byte-identical bags, contents + sidecar per REFERENCE | pass | two builds byte-identical, 1,531 members, sidecar = the archive line |
| B-12 | `ckc certify <id>` + `ckc certify --cases`: rc 0 | pass | job guideline + combination of B-0 |
| B-13 | `ckc v1 model <manifest> [<question>]` + `ckc v1 model-check`: the empty smoke, CDC + a patient, a question, a wrong list, an inadmissible manifest → each outcome's rc, stdout, stderr per contract `wfc` D9 | pass | CDC + the dose patient: 6,672 lines in 8 s, `model-check` ok, the question = its committed answers; a wrong list rc 1 `model(line(10))`, an inadmissible document rc 1, a missing file rc 2, the deadline rc 3, usage rc 2 |
| B-14 | `ckc obligations` + `ckc v1 combination-check` over CDC + a planted second guideline: `ok`, `found`, `refused` lines | pass | CDC + a guideline apart: four `ok`; + a defeating one: aggregate `found`; + a loop: recursion `refused` |
| B-15 | `ckc v1` `check`, `aggregate-check`, `recursion-check`, `answer`, `trace`, `trace-check` over CDC's committed files: rc + bytes = the committed ones | pass | 494 files, 1,821 obligations, 15,643 rule clauses; answers + traces of 6 questions byte-identical |
| B-16 | `ckc compendium merge`, `probe`, `apply` over planted inputs in a scratch copy: rc, tables, refusals | pass | refusals, `probe` over a stand-in `curl`, `apply` by hand; the accepted `merge` = suite `compendium` |
| B-17 | `ckc bench gen`, `run`, `cold`, `grade` over a small instance; `tools/sb-run-manifest-rerun`; `tools/sb-series` up to its guards (a series itself needs the user's ruling on its machine) | fail→fixed 22e6f7d55 | `gen`, `run`, `cold`, `grade` rc 0. Findings (minor): the rerun tool could not complete; `sb-series` without its instances cycled the CPU shield through every row |
| B-18 | `just tools` + `just swipl` on an installed toolchain: rc 0, nothing reinstalled; both on an empty toolchain | pass | installed: rc 0, nothing reinstalled; empty: tools 571 s, SWI-Prolog 213 s, rc 0 |
| B-19 | `just outdated`: rc 0, `held` rows alone | pass | rc 0, `held` rows alone |
| B-20 | `just kani`, `just kani-advisories`, `just image-scan`: rc 0 | pass | rc 0 each; Kani 553 s |
| B-21 | `just fuzz` (weekly length): rc 0, every reader ran | pass | CI run 51803491256 |
| B-22 | `just late-mutants`: rc 0, each row at its pinned first violation | pass | rc 0, 1,962 s |
| B-23 | `just mutants` on one credited target: runs, output written, rc per cargo-mutants | pass | 16 of 16 mutants caught |
| B-24 | `just bump-tool`, `bump-kani`, `bump-verus`, `bump-crate` at the pinned versions (scratch clone): lock files byte-identical | pass | 12 tools, Kani, Verus, one crate: tree byte-identical |
| B-25 | `just ledger`, `ledger-classify`, `ledger-import` over a scratch ledger: rows, verdicts, a second import adds nothing | pass | a second import adds nothing |
| B-26 | `ckc` surface: no argument, `--help`, an unknown subcommand, each subcommand's usage error → usage text + rc | pass | 34 invocations |
| B-27 | REFERENCE § Releasing dry run in a scratch clone (throwaway key) + the merge rehearsal `.agent/archive/rehearsals/release-merge.py` | fail→fixed 22309737c | steps 1–5, 7, 9–11 + 15 of § Releasing + "To verify a release" in a scratch clone with a throwaway key: archive, checksum file, signed tag, bag, two approved rows counted; step 14 = the merge rehearsal green, its 7 red inputs fire; steps 12 + 13 (Zenodo, `CITATION.cff`) = the user's, not run. Finding (major): `just release-kb` packed HEAD while the checkout held an uncommitted ledger |
| B-28 | README + REFERENCE as an outsider: every command a reader is told to run, in a fresh clone | pass | a fresh clone with its own toolchain: `ui render`, `ui check`, `release-manifest`, `dist build`, `check combination`, `trust-audit`, `compile`, `queries` rc 0, tree unchanged; `check`, `certify` = B-0 |
| B-29 | REFERENCE § Loading a whole knowledge base in plain SWI-Prolog over a built archive: every listing runs + answers as stated | pass | a built archive: every listing runs, 288 should statements, 7 category-A = the committed answers, a second identifier refused |
| B-30 | `just ci <unit>` on the closing commit, clean tree: green | pass | `just ci` on the closing commit = this ledger's own commit: its run is named by the step ledger + the `main` push |

### Lens × module

| id | lens | module | verdict | evidence |
|---|---|---|---|---|
| C-sem | correctness | sem (two readers) | fail→fixed d1ab27d25 | reviewer-1, reviewer-2: r1-F2 minor, r1-F4 major, r2-F3 minor, r2-F5 major, r2-F8 minor, r2-F9 major |
| K-sem | cleanup | sem (two readers) | fail→fixed d1ab27d25 | reviewer-1, reviewer-2: r1-F5 minor, r1-F8 minor, r1-F9 minor, r2-F6 minor, r2-F7 minor, r2-F10 minor |
| A-sem | altitude | sem (two readers) | pass | reviewer-1, reviewer-2: No domain-specific branch in the reviewed semantic paths. Inspected operator deferral, typed amount dispatch, metadata treatment, G3 individual slots, static abstraction and goal guards. Literal and … |
| S-sem | claim soundness | sem (two readers) | fail→fixed fd33a1cf4 d1ab27d25 | reviewer-1, reviewer-2: r1-F1 major, r1-F2 minor, r1-F3 minor, r1-F4 major, r1-F6 major, r1-F7 minor, r2-F1 minor, r2-F2 minor, r2-F3 minor, r2-F4 minor, r2-F5 major, r2-F9 major, r2-F11 minor |
| V-sem | verification integrity | sem (two readers) | fail→fixed d1ab27d25 | reviewer-1, reviewer-2: r1-F4 major, r2-F3 minor, r2-F5 major, r2-F8 minor, r2-F9 major |
| C-cust | correctness | cust (two readers) | fail→fixed d1ab27d25 | reviewer-3, reviewer-4: r3-F4 major, r3-F5 minor, r4-F3 major, r4-F6 minor |
| K-cust | cleanup | cust (two readers) | fail→fixed d1ab27d25 | reviewer-3, reviewer-4: r3-F3 minor, r3-F6 minor, r3-F7 minor, r4-F1 minor, r4-F4 minor, r4-F9 minor, r4-F10 minor |
| A-cust | altitude | cust (two readers) | pass | reviewer-3, reviewer-4: K4/K5/align/release: no document- or guideline-specific branch found outside the specified vocabulary, renderer and schema copy. F4 is a general lexical parser bug, not special treatment of one … |
| S-cust | claim soundness | cust (two readers) | fail→fixed d1ab27d25 fd33a1cf4 fb3395ca9 | reviewer-3, reviewer-4: r3-F1 minor, r3-F2 minor, r3-F5 minor, r3-F7 minor, r4-F1 minor, r4-F2 minor, r4-F5 minor, r4-F7 minor, r4-F8 major |
| V-cust | verification integrity | cust (two readers) | fail→fixed d1ab27d25 | reviewer-3, reviewer-4: r3-F4 major, r3-F5 minor, r4-F3 major, r4-F6 minor |
| C-emit | correctness | emit (two readers) | fail→fixed d1ab27d25 | reviewer-5, reviewer-6: r5-F1 major, r5-F3 blocker, r5-F4 major, r5-F5 minor, r5-F7 major (deferred: `.agent/deferred.md` Denials with a detail), r5-F8 major, r5-F9 major, r6-F1 major, r6-F2 major (ruled: no defect), r6-F3 minor, r6-F5 minor, r6-F8 major, r6-F10 major, r6-F12 minor |
| K-emit | cleanup | emit (two readers) | fail→fixed d1ab27d25 | reviewer-5, reviewer-6: r5-F2 minor, r5-F6 minor, r6-F4 minor, r6-F11 minor |
| A-emit | altitude | emit (two readers) | fail→fixed d1ab27d25 | reviewer-5, reviewer-6: r5-F3 blocker, r6-F2 major (ruled: no defect), r6-F3 minor, r6-F8 major, r6-F10 major |
| S-emit | claim soundness | emit (two readers) | fail→fixed d1ab27d25 fd33a1cf4 | reviewer-5, reviewer-6: r5-F1 major, r5-F3 blocker, r5-F4 major, r5-F5 minor, r5-F7 major (deferred: `.agent/deferred.md` Denials with a detail), r5-F8 major, r5-F9 major, r6-F1 major, r6-F3 minor, r6-F6 minor, r6-F7 minor, r6-F8 major, r6-F9 minor, r6-F10 major, r6-F12 minor |
| V-emit | verification integrity | emit (two readers) | fail→fixed d1ab27d25 | reviewer-5, reviewer-6: r5-F1 major, r5-F3 blocker, r5-F4 major, r5-F9 major, r6-F1 major, r6-F2 major (ruled: no defect), r6-F5 minor, r6-F8 major, r6-F10 major |
| C-check | correctness | check | fail→fixed fb3395ca9 | reviewer-7: r7-F1 minor, r7-F2 minor, r7-F3 major, r7-F4 major, r7-F5 minor, r7-F6 major, r7-F7 major, r7-F8 major, r7-F10 major |
| K-check | cleanup | check | fail→fixed fb3395ca9 | reviewer-7: r7-F9 minor |
| A-check | altitude | check | fail→fixed fb3395ca9 | reviewer-7: r7-F4 major |
| S-check | claim soundness | check | fail→fixed fb3395ca9 fd33a1cf4 | reviewer-7: r7-F1 minor, r7-F2 minor, r7-F3 major, r7-F5 minor, r7-F6 major, r7-F7 major, r7-F8 major, r7-F10 major, r7-F11 minor |
| V-check | verification integrity | check | fail→fixed fb3395ca9 | reviewer-7: r7-F1 minor, r7-F2 minor, r7-F3 major, r7-F4 major, r7-F5 minor, r7-F6 major, r7-F7 major, r7-F8 major, r7-F10 major |
| C-cli | correctness | cli | fail→fixed 8b8ae6c9c | reviewer-8: r8-F1 major, r8-F2 minor, r8-F3 minor, r8-F4 minor |
| K-cli | cleanup | cli | fail→fixed 8b8ae6c9c ea94255bc | reviewer-8: r8-F5 minor, r8-F16 minor |
| A-cli | altitude | cli | fail→fixed 8b8ae6c9c | reviewer-8: r8-F2 minor |
| S-cli | claim soundness | cli | fail→fixed 8b8ae6c9c | reviewer-8: r8-F1 major, r8-F3 minor, r8-F4 minor |
| V-cli | verification integrity | cli | fail→fixed 8b8ae6c9c | reviewer-8: r8-F1 major, r8-F2 minor, r8-F3 minor, r8-F4 minor |
| C-bench | correctness | bench | fail→fixed ea94255bc | reviewer-8: r8-F6 major, r8-F7 major, r8-F8 major, r8-F9 major, r8-F10 minor, r8-F11 major, r8-F12 major, r8-F14 major, r8-F17 minor |
| K-bench | cleanup | bench | pass | reviewer-8: Inspected loader, transform, iteration, procfs and report paths. Independent identity frame in run_manifest/inventory checks generated bytes, not a dead duplicate. No additional merge-blocking … |
| A-bench | altitude | bench | fail→fixed ea94255bc | reviewer-8: r8-F11 major, r8-F17 minor |
| S-bench | claim soundness | bench | fail→fixed ea94255bc | reviewer-8: r8-F6 major, r8-F7 major, r8-F8 major, r8-F9 major, r8-F10 minor, r8-F11 major, r8-F12 major, r8-F13 minor, r8-F14 major |
| V-bench | verification integrity | bench | fail→fixed ea94255bc | reviewer-8: r8-F6 major, r8-F7 major, r8-F8 major, r8-F9 major, r8-F10 minor, r8-F11 major, r8-F12 major, r8-F14 major, r8-F17 minor |
| C-ui | correctness | ui | fail→fixed 315243e0d d1ab27d25 | reviewer-9: r9-F1 major, r9-F2 major, r9-F3 major, r9-F4 major, r9-F13 minor, r9-F15 minor |
| K-ui | cleanup | ui | fail→fixed 315243e0d | reviewer-9: r9-F5 minor, r9-F14 minor |
| A-ui | altitude | ui | pass | reviewer-9: Route-first per-guideline loading, lock lifetime across read→check→rename, candidate validation and rollback, common CDP path, no domain-specific workaround in UI shell. Narrow CSS ancestor and width … |
| S-ui | claim soundness | ui | fail→fixed 315243e0d d1ab27d25 fd33a1cf4 | reviewer-9: r9-F1 major, r9-F2 major, r9-F12 minor, r9-F13 minor, r9-F15 minor |
| V-ui | verification integrity | ui | fail→fixed 315243e0d | reviewer-9: r9-F1 major, r9-F3 major, r9-F4 major, r9-F13 minor |
| C-recipes | correctness | recipes | fail→fixed 1bb53c6e8 | reviewer-9: r9-F6 major, r9-F7 major, r9-F8 minor, r9-F9 minor, r9-F10 major, r9-F11 minor, r9-F17 minor |
| K-recipes | cleanup | recipes | fail→fixed 315243e0d | reviewer-9: r9-F14 minor |
| A-recipes | altitude | recipes | pass | reviewer-9: Read gate decomposition, release wrapper, step ledger, mutation loop, upstream adapters and pin derivation. No separate domain-specific patch to shared infrastructure found. Drift predicate and … |
| S-recipes | claim soundness | recipes | fail→fixed 1bb53c6e8 fd33a1cf4 | reviewer-9: r9-F6 major, r9-F7 major, r9-F8 minor, r9-F11 minor, r9-F16 minor, r9-F17 minor |
| V-recipes | verification integrity | recipes | fail→fixed 1bb53c6e8 | reviewer-9: r9-F6 major, r9-F7 major, r9-F8 minor, r9-F9 minor, r9-F10 major, r9-F11 minor, r9-F17 minor |
| C-harness | correctness | harness | fail→fixed ea94255bc | reviewer-8: r8-F15 minor |
| K-harness | cleanup | harness | fail→fixed ea94255bc | reviewer-8: r8-F16 minor |
| A-harness | altitude | harness | pass | reviewer-8: The 11 fuzz targets share production readers; Kani calls contract entry points; case-specific Verus flags stay with the cases. No further per-case workaround in shared machinery that warrants a block. |
| S-harness | claim soundness | harness | pass | reviewer-8: Kani comments match two selected chars and 8-byte/40+2-byte rejection-offset checks, not parser completeness. Verified prefix from committed rec01-imp01. Only three harnesses scheduled; two deferred … |
| V-harness | verification integrity | harness | fail→fixed ea94255bc | reviewer-8: r8-F15 minor |
| C-tests-a | correctness | tests-a | fail→fixed e035df334 | reviewer-10: r10-F2 major, r10-F3 minor, r10-F4 minor, r10-F6 minor, r10-F7 major, r10-F9 minor |
| K-tests-a | cleanup | tests-a | fail→fixed e035df334 | reviewer-10: r10-F1 minor, r10-F10 minor |
| V-tests-a | verification integrity | tests-a | fail→fixed e035df334 fb3395ca9 | reviewer-10: r10-F2 major, r10-F3 minor, r10-F4 minor, r10-F5 major, r10-F7 major, r10-F8 minor |
| C-tests-b | correctness | tests-b | fail→fixed fb3395ca9 ea94255bc e035df334 8b8ae6c9c | reviewer-11: r11-F4 minor, r11-F9 minor, r11-F12 minor, r11-F18 minor |
| K-tests-b | cleanup | tests-b | fail→fixed e035df334 ea94255bc | reviewer-11: r11-F1 minor, r11-F2 minor, r11-F5 minor, r11-F12 minor, r11-F17 minor |
| V-tests-b | verification integrity | tests-b | fail→fixed e035df334 fb3395ca9 ea94255bc | reviewer-11: r11-F2 minor, r11-F3 minor, r11-F6 major, r11-F7 minor, r11-F8 minor, r11-F9 minor, r11-F10 major, r11-F11 minor, r11-F13 major, r11-F14 minor, r11-F15 minor, r11-F16 minor |
| C-tests-c | correctness | tests-c | fail→fixed fb3395ca9 315243e0d | reviewer-12: r12-F1 blocker, r12-F2 major, r12-F6 major, r12-F14 major |
| K-tests-c | cleanup | tests-c | fail→fixed 315243e0d | reviewer-12: r12-F5 minor, r12-F7 minor, r12-F15 minor |
| V-tests-c | verification integrity | tests-c | fail→fixed fb3395ca9 315243e0d e035df334 1bb53c6e8 | reviewer-12: r12-F2 major, r12-F3 minor, r12-F4 minor, r12-F6 major, r12-F8 minor, r12-F9 minor, r12-F10 major, r12-F11 minor, r12-F12 minor, r12-F13 minor, r12-F16 minor |
| S-docs | claim soundness | docs | fail→fixed fd33a1cf4 | reviewer-13: r13-F1 minor, r13-F2 minor, r13-F3 major, r13-F4 minor, r13-F6 minor, r13-F7 minor, r13-F8 minor, r13-F9 major, r13-F10 minor, r13-F11 major, r13-F12 major, r13-F16 minor, r13-F17 minor, r13-F18 major, r13-F19 minor, r13-F20 major, r13-F21 minor, r13-F22 major, r13-F23 minor, r13-F24 minor, r13-F25 major, r13-F29 major, r13-F30 minor, r13-F31 major, r13-F32 major, r13-F33 minor |
| K-docs | cleanup | docs | fail→fixed fd33a1cf4 | reviewer-13: r13-F2 minor, r13-F3 major |
| S-agent | claim soundness | agent | fail→fixed fd33a1cf4 | reviewer-13: r13-F5 major, r13-F13 major, r13-F14 minor, r13-F15 minor, r13-F26 minor, r13-F27 minor, r13-F28 minor |
| K-agent | cleanup | agent | fail→fixed fd33a1cf4 | reviewer-13: r13-F5 major, r13-F13 major, r13-F15 minor, r13-F27 minor |
| V-corpus | verification integrity | corpus | fail→fixed fb3395ca9 | reviewer-7: r7-F3 major, r7-F5 minor, r7-F6 major |

### Spec fit

| id | clause | verdict | evidence |
|---|---|---|---|
| F-I1 | `Intent` goal 1: an executable KB that software can query + combine; conditions, timing, severity, strength, preference kept | fail→fixed fd33a1cf4 | reviewer-13: r13-F9 major |
| F-I2 | `Intent` goal 2: clinician-auditable compilation; the coverage plan tracks each gap class; the review is as easy as possible | fail→fixed fd33a1cf4 | reviewer-13: r13-F4 minor, r13-F5 major |
| F-I3 | `Intent` goal 3: verified-kernel pattern; small human-read spec, pinned checker, escape audit, custody chain, translation validation, SWI-Prolog an untrusted producer | fail→fixed fd33a1cf4 | reviewer-2, reviewer-13: r13-F18 major, r13-F19 minor, r13-F20 major, r13-F26 minor |
| F-I4 | `Intent` scope: fetch, normalize, compile, review locally, export deterministically; no serving layer, no language model at run time; human-read = ACE + spec + named Prolog closure | pass | reviewer-13: check/compendium, corpus.md workflow, pipeline_emit.rs, ui/serve.rs loopback, pipeline_release.rs + dist.rs, CLI command inventory, Cargo and vendor provenance; no general serving or inference-model … |
| F-D1 | `Decisions` 1: Product = KB artifacts | pass | reviewer-13: Inventory: 494 each ACE, PL and align, 6 questions/answer/trace sets, lexicon and word table, review manifest and optional ledger, schema.pl. dist build found 1531 members. No new patient-language … |
| F-D2 | `Decisions` 2: Language boundary: Prolog owns ACE→knowledge emission | pass | reviewer-5: PROVENANCE; fork diff against 7af31add: README + unused demo Clex only beyond compiler and provenance. Compile/question/proof dispatch; separate 60-line drs_dump.pl. Worker replays proof worlds for … |
| F-D3 | `Decisions` 3: Consumption→Rust affirmed: no mature Prolog verifier → that role… | pass | reviewer-1: Public v1_answer, aggregate_check, recursion_check, trace + trace_check bind Rust specs via contract.rs:49–241. certify_doc/query:516,636 bind translation validation; only emission + the untrusted … |
| F-D4 | `Decisions` 4: Verification line | fail→fixed d1ab27d25 | reviewer-2: r2-F9 major |
| F-D5 | `Decisions` 5: Search order | pass | reviewer-1, reviewer-2: engine.rs, trace.rs and k2_select/k3_select: leftmost nonwaiting selection, prefix restoration, cut/NAF and nonground built-in barriers, redo, recursion scan. probe.py verified content-first first … |
| F-D6 | `Decisions` 6: Patient answers | fail→fixed d1ab27d25 | reviewer-1, reviewer-2: r1-F4 major, r2-F5 major |
| F-D7 | `Decisions` 7: Scale target | pass | reviewer-8: Spec :35 explicit historical limits at a7093ff9c. Regrade equals report (cmp 0). Recomputed from logs after replacing void r6 with r6r: 1,115 calls, 584 warm ×100, max 31.004557568 s and … |
| F-D8 | `Decisions` 8: IMP accepted risks | pass | reviewer-8: Spec :36. No cold SLA, ×1,000 or all-shared claim (REFERENCE :1872–95; deferred :19–20); SWI-only validation (REFERENCE :823, model_cli and imp_acceptance_model). Kani three only, inactive pair … |
| F-D9 | `Decisions` 9: Review custody | fail→fixed fb3395ca9 | reviewer-3, reviewer-4: r4-F8 major |
| F-D10 | `Decisions` 10: Spine: M5 closed | pass | reviewer-13: Seven archived M5 base contracts plus subunits, m5u2 R1–R30, exit at 76948f553, M7 deferred classes, .agent/deferred.md:16–22 covers scale 9–12,18,22 and second-guideline gate. No polling future … |
| F-D11 | `Decisions` 11: Schema evolution | pass | reviewer-5: 494 schema_version(2) facts in 494 committed CDC files, 6 v2 tags in 6 questions. Synthetic version-2 doc and Who sleeps? certify; changing only version gives check rc 2 + certify-one rc 1 each, … |
| F-D12 | `Decisions` 12: Strength class | fail→fixed d1ab27d25 | reviewer-5, reviewer-6: r5-F7 major (deferred: `.agent/deferred.md` Denials with a detail), r6-F2 major (ruled: no defect), r6-F3 minor |
| F-D13 | `Decisions` 13: Authoring principle | fail→fixed fd33a1cf4 | reviewer-13: r13-F29 major |
| F-D14 | `Decisions` 14: Numeric threshold | fail→fixed d1ab27d25 | reviewer-1, reviewer-5, reviewer-6: r5-F8 major |
| F-D15 | `Decisions` 15: Prohibitions | fail→deferred | reviewer-5, reviewer-6: r5-F7 major (deferred: `.agent/deferred.md` Denials with a detail) |
| F-D16 | `Decisions` 16: Condition scope | fail→fixed d1ab27d25 | reviewer-5, reviewer-6: r5-F9 major, r6-F8 major |
| F-D17 | `Decisions` 17: Deontic conditions | fail→deferred | reviewer-5, reviewer-6: r5-F7 major (deferred: `.agent/deferred.md` Denials with a detail) |
| F-D18 | `Decisions` 18: Judgment words | pass | reviewer-5, reviewer-6: jdg_pass, judgment_records, m6_judgment. Fresh exclusion + NAF run yielded sleep, patient, run in table order after date metadata, no apply from consequent; same result after Horn split, one record … |
| F-D19 | `Decisions` 19: Dose arithmetic | fail→fixed d1ab27d25 | reviewer-5, reviewer-6: r5-F3 blocker, r6-F10 major |
| F-D20 | `Decisions` 20: Witness selection | pass | reviewer-5, reviewer-6: ws_select, witness.rs, m6_cands/fragment/witness and ws_cell_invariance/complete/default_chain. certify-one walks: [1,-1,0,1/2,2] got winner digits 1,4 for NAF geq/leq 1; 1/2 literal-only got empty … |
| F-D21 | `Decisions` 21: Review UI | pass | reviewer-3, reviewer-4: ui.rs:379-1997 + registry, K5 document/guideline/meanings/exclusion/records, CSS and script. CDC render under 256 KiB stack: 497 pages, all 494 ACE bodies byte-equal after HTML decoding; disclosure … |
| F-D22 | `Decisions` 22: Publication scope | fail→fixed fb3395ca9 fd33a1cf4 | reviewer-7: r7-F7 major, r7-F11 minor |
| F-D23 | `Decisions` 23: Supersession | pass | reviewer-5, reviewer-6: sup1_pass, supersession_pass, m6_supersession, m7_supersession. 20240229: 7/7 clauses dated for exclusion with should condition, no self-guard. Root should 5/5 dated and scoped, root can 0/5. Proof … |
| F-D24 | `Decisions` 24: Corpus: knowledge-only fixture-free ACE compiled under the schema | fail→fixed fb3395ca9 | reviewer-7: r7-F7 major |
| F-D25 | `Decisions` 25: Deps minimal + enumerated | fail→fixed 1bb53c6e8 | reviewer-9: r9-F10 major |
| F-D26 | `Decisions` 26: Announcement | fail→fixed fd33a1cf4 | reviewer-13: r13-F3 major, r13-F4 minor, r13-F11 major, r13-F21 minor, r13-F25 major |
| F-D27 | `Decisions` 27: Review: check set fixed before reading; every row adjudicated | pass | reviewer-13: Review law late.md:21–28, fixed seeded check set, .agent/review.md has only header and archived-ledger links. Scope: process and ledger representation in this snapshot, not a reconstruction of each … |

### Conformance

A row = a bullet or paragraph of the file's body, counted from its top.

| id | clause | verdict | evidence |
|---|---|---|---|
| L-claude-5 | Install/configure project-local; work within the launch dir + children; every file there… | pass | reviewer-14: justfile:8–13; recipes:3247 checks defaults; traversal and permissions are session policy. |
| L-claude-9 | Git: pushes = yours, directly (solo work from one machine; the remote moves only by a… | fail→fixed fb3395ca9 | reviewer-14: r14-F4 major |
| L-claude-10 | Gate command = the full check chain `.claude/rules/` records, with the fast gate beside… | fail→fixed 1bb53c6e8 | reviewer-14: r14-F17 major |
| L-claude-14 | UI, UI copy, charts + figures, 2D/3D animation → read `.agent/law/design.md` first. | n/a | session action: Design law present (2,880 bytes); read-first is a session action. |
| L-claude-15 | Task close → remove the temporary + stale artifacts + dangling symlinks it left in… | n/a | task-local cleanup: 13,455 index entries, zero mode 120000. No touched-path set on a frozen snapshot. |
| L-claude-16 | AI agents = the sole developers → agent-optimized = the default for every text outside… | pass | reviewer-14: ops:25 narrows signs; agent_law.rs:27,124 covers four costly signs; sampled density on rules. |
| L-claude-17 | State rules, facts + warnings plainly, without provenance (dates, discovery events,… | pass | reviewer-14: Read eight rule files. Dates and versions there specify operative assumptions rather than commit narratives. |
| L-claude-18 | Prompts + instruction files state task, finish line + constraints; thinking depth = the… | pass | reviewer-14: No word or line limit in rule checks read. |
| L-claude-19 | Instruction files = yours to maintain → update any the moment it's improvable; a flaw in… | fail→fixed fb3395ca9 | reviewer-14: r14-F4 major |
| L-claude-20 | `.claude/rules/` reaches MAIN + every teammate with no brief line (one started before a… | fail→fixed fb3395ca9 | reviewer-14: r14-F5 major |
| L-claude-21 | `@path` imports (instruction files) + attaches (my messages) a file CC leaves unloaded;… | fail→fixed fb3395ca9 | reviewer-14: r14-F6 minor |
| L-claude-22 | Human-facing = surfaces a person reads at consumption time: messages to me, shipped… | fail→fixed fb3395ca9 | reviewer-14: r14-F8 minor |
| L-claude-23 | Elegant, tightly-scoped modular components; deduplicate; KISS + UNIX where apt; refactor… | pass | reviewer-14: Judgment on enforcement modules, not a second full code review. |
| L-claude-24 | Comments = the `why` fresh agents would otherwise re-derive every pass: the constraint,… | pass | reviewer-14: Sample: agent_law.rs:15,25, agent_spec.rs:20, fork.rs:216, recipes.rs:3244 explain their constraints. |
| L-claude-25 | Target sufficient scope, evidence-backed claims + real success criteria. Established… | pass | reviewer-14: TF D2/P1–P3, inc P1–P6 and sb2 D4 state success criteria and tests. |
| L-claude-27 | Units = the shortest path to the consumable artifact, and that alone. Off-path… | fail→fixed fb3395ca9 | reviewer-14: r14-F7 minor |
| L-claude-28 | Checks, tests, `Verification integrity`, `Assurance tier` + review law bind shipped code… | fail→fixed e035df334 | reviewer-14: r14-F11 minor |
| L-claude-37 | `.agent/spec.md` = the sole attached state, imported at the top of this file → MAIN +… | fail→fixed fb3395ca9 | reviewer-14: r14-F6 minor, r14-F7 minor |
| L-claude-39 | Routed state: `Phase` line 1 = `<PHASE> — <scope>`; below it my request verbatim, `>` on… | pass | reviewer-14: MAINTAIN scope, three > request lines, one suspended release line, matching Q and PR rows. No independent raw user transcript. |
| L-claude-40 | This file, `.agent/law/`, `.claude/agents/` + `.agent/spec-lint` = copies of a shared… | pass | reviewer-14: Checked keyed overrides for branch, gate, ledger, notation, corpus flow and unit review. No external template comparison. |
| L-claude-41 | Rules upkeep rides the `Tasks` clearing: each phase close + each MAINTAIN request close… | fail→fixed fd33a1cf4 fb3395ca9 | reviewer-14: r14-F1 minor, r14-F5 major, r14-F12 minor, r14-F16 minor, r14-F28 minor |
| L-bench-1 | Frozen bytes: `bench/sb/annex/` + `bench/sb/semantics.md` (the run manifest + the… | fail→fixed ea94255bc | reviewer-14: r14-F14 major |
| L-bench-2 | `ckc bench run <root> <instance dir> <calls> <work dir>` = the library path a program… | fail→fixed fd33a1cf4 | reviewer-14: r14-F15 minor |
| L-bench-3 | `ckc bench grade <runs> [<attempt>]` = the verdict + the report from the logs alone… | pass | reviewer-14: bench_grade 10/10; plan.rs:80–114, grade.rs:153–245. 34 planned rows, 35 attempts plus series.tsv. |
| L-bench-4 | Series = `tools/sb-series run <root> <new runs dir>` from a clean tree + its release… | pass | reviewer-14: tools/sb-series:24–151 traced. No host changes or heavy series run. Grader controls cover recorded conditions, not host restoration. |
| L-bench-5 | Record = `bench/sb/acceptance/runs/` + `report.md`. It stands for the tree as long as the… | fail→fixed fd33a1cf4 | reviewer-14: r14-F16 minor |
| L-bench-6 | Firing: `rust/ckc/tests/bench_grade.rs` (every rule of D4 planted alone over a synthetic… | pass | reviewer-14: bench_grade 10 passed; bench_run refusal passed, remaining cases source read, including five early producer failures. Generator and fixture checks inspected only. |
| L-bench-7 | Closed campaigns of the retired certificate design: `.agent/archive/sb1-pool/` (plans,… | pass | reviewer-14: Archive directories exist, including pool receipts, t460p records, sb2/p11.md and wfs.pl.in. Historical pointers, not live acceptance. |
| L-clinician-design-P1 | This project's human surfaces = clinician-facing in a conservative clinical setting →… | fail→fixed fd33a1cf4 315243e0d | reviewer-15: r15-F14 minor, r15-F16 major |
| L-compiler-1 | One schema on main, identifier 2 (contracts `.agent/archive/contracts/c1.md` + `id2`; the… | fail→fixed fd33a1cf4 | reviewer-15: r15-F6 minor |
| L-compiler-2 | Schema revision migration (declaration indicators added) =… | pass | reviewer-15: revise.py:99–113,288–377,400–524,527–569. archive/s2-revise-base tag resolves; historical digest not regenerated. (6 clauses) |
| L-compiler-3 | Writer: a document clause line (rule or fact) spells each variable that occurs once in it… | pass | reviewer-15: Fork:624–680,760–802; v1text read_v1, drs_dump.pl:41–48 and model_producer.pl:318–330. (6 clauses) |
| L-compiler-4 | Editing gotchas: read DRS fields via `arg/3` + `==` (unification silently instantiates… | fail→fixed fd33a1cf4 | reviewer-15: r15-F7 minor, r15-F9 minor |
| L-compiler-5 | Modes = compile, proof, question; the composition modes (check, aggregate-check,… | pass | reviewer-15: fork:389–442,2167–2204; v1_cli.rs:177–193; check.rs:1593–1664; replay.rs:476–541; isolated liveness plant. (6 clauses) |
| L-compiler-6 | Bounded replay (per-doc P7 in the fork; aggregate P9 in the kernel with the same bounds):… | pass | reviewer-15: Fork:3559–3638,4771–4930,4945–5218; engine.rs:23–28; emission/custody suite controls. (14 clauses) |
| L-compiler-8 | Root exact groups (contract `.agent/archive/contracts/root-exact.md`): APE wraps an… | pass | reviewer-15: Fork:2106–2161, emit.rs:212/241, root_exact t1–t5 and probes. 1819 sentences: no root at-most/less candidate. (4 clauses) |
| L-compiler-9 | tests/red: every probe pins class + rc + byte-exact stderr through its required `.expect`… | fail→fixed fd33a1cf4 fb3395ca9 | reviewer-15: r15-F7 minor, r15-F10 minor |
| L-corpus-P1 | Protocol = docs/REFERENCE.md § Operating; supported ACE constructs = the `ace_to_pl.pl`… | pass | reviewer-15: REFERENCE:1962–2094, fork:8–110, compendium.rs merge consistency and replay (3 clauses) |
| L-corpus-9 | Inexpressible protocol: a normative statement the controlled language cannot express →… | pass | reviewer-15: 927 coverage rows, zero inexpressible. check.rs:215,818; k4_coverage_rows:249–262 (4 clauses) |
| L-corpus-10 | Typing = spec Decisions `Authoring principle`: a meaning some schema carrier holds is… | pass | reviewer-15: scan.py: 494 ACE ↔ notes ↔ coverage; check/{corpus,projection}.rs (3 clauses) |
| L-corpus-11 | Align authoring (`ckc align <gid> <docid>` stdin rows… | pass | reviewer-15: scan.py: 494 paired files, 20,008 spans. rec01 g7 src 255/479 around 354; rec08-imp13 g7 src 165/185 (7 clauses) |
| L-corpus-12 | Vocabulary table (`guidelines/<id>/vocabulary.tsv`; grammar = `docs/REFERENCE.md` §… | pass | reviewer-15: scan.py: all 500 records bind the table; 0 bare daily or root-upper matches. q12, q13, nt1, root-exact (13 clauses) |
| L-corpus-13 | Dose arithmetic (contracts `.agent/archive/contracts/da2.md`, `da3.md`; REFERENCE §… | fail→fixed fd33a1cf4 fb3395ca9 | reviewer-15: r15-F1 minor, r15-F2 major |
| L-corpus-14 | Hedges (contract `.agent/archive/contracts/s2.md` D10; shapes = REFERENCE § Strength… | pass | reviewer-15: 125 may, all subjects checked by preceding noun; 11 -ly before modals, all copulas. probes.py shape (12 clauses) |
| L-corpus-15 | Scope exclusions (contract cs1; REFERENCE § Scope exclusions; the guideline's table holds… | pass | reviewer-15: 12/12 exclusion forms → 12 heads, including all three S7-02 discharge exceptions; 10,080 guards. (10 clauses) |
| L-corpus-16 | Absence conditions (user ruling, CS2b; per-sentence table… | pass | reviewer-15: 68 NAF sentences; checked notes terms incl. S7-02:190 and all ten weak keyword hits against CS2b rows. (4 clauses) |
| L-corpus-17 | Superseded statements (spec Decisions `Supersession`; contract… | fail→fixed fd33a1cf4 | reviewer-15: r15-F4 minor |
| L-corpus-18 | Judgment words (user ruling; contract `.agent/archive/contracts/jdg.md`; REFERENCE §… | fail→fixed fd33a1cf4 | reviewer-15: r15-F4 minor |
| L-corpus-19 | Duties that share a referent the source names once (`collaborate on a plan and share… | pass | reviewer-15: probes.py shape: sibling definite → anaphor warning, rc1; same-box coordination → rc0 with one opioid. (4 clauses) |
| L-corpus-20 | Prohibitions = SHOULD over a negation (spec Decisions `Prohibitions`): `If … then it is… | fail→fixed fd33a1cf4 | reviewer-15: r15-F3 major |
| L-corpus-21 | Generic claims about a role quantify: `Every clinician can often misunderstand …`, never… | pass | reviewer-15: No root A clinician / A patient matches in 1,819 sentences; 610 start Every. derived.rs:18–78. (2 clauses) |
| L-corpus-22 | A source example (`e.g.`) → an inert example fact (`A medication-combination-example… | pass | reviewer-15: 146 example lines; 361 distinct actual root example nouns. Only two regimen nouns read as conditions, by their own worked examples. (4 clauses) |
| L-corpus-23 | Derived referents: every indefinite of a rule or universal consequent outside a box… | pass | reviewer-15: derived.rs:18–124, archive SKO scan (sko-census/scan.py): 97/97 keys, no delta. (6 clauses) |
| L-corpus-24 | A `vocabulary.tsv` byte change re-pins two fixture families anchored on the CDC table:… | pass | reviewer-15: Table SHA 3715d853…: 3 current + 2 one-digit-corrupt anchors, 10 appended-row 161 expectations. (4 clauses) |
| L-corpus-25 | A change of `pl/cdc2022-opioid-rec02.pl`'s line count or `audit/derived-entities.tsv`'s… | fail→fixed fb3395ca9 | reviewer-15: r15-F5 minor |
| L-corpus-26 | A committed question's ACE edit re-projects its `queries/pl/<qid>.pl` (variables… | pass | reviewer-15: All seven query edits in tests/certify/cases.tsv still anchor. certify_cases_cli.rs:297–319. (3 clauses) |
| L-corpus-27 | `rights.tsv`: header `profile	statement	url	retrieved	note`; profiles… | pass | reviewer-15: rights.tsv:1–2, pipeline_release.rs:185–231,481,543; tests/dist/cases.tsv:6–16 (3 clauses) |
| L-corpus-28 | Committed corpus + query artifacts change only through `ckc compile` / `ckc queries` from… | pass | reviewer-15: Input provenance procedural; byte checks in pipeline_emit, documents, queries, certify; 494 + 6 sets matched (2 clauses) |
| L-harness-1 | Suite = `rust/ckc/tests/<suite>.rs` (`just test` runs all, one = `cargo test --test… | fail→fixed ea94255bc | reviewer-14: r14-F21 minor |
| L-harness-2 | Suites by area (the fast gate's choice, `ops.md`): | pass | reviewer-14: All 83 top-level source files represented. Eleven named kernel modules exist. tf_harness and reader inventory passed. The gate checks inclusion, not reverse or semantic completeness. |
| L-harness-3 | Unit tests of `ckc` stand in its library: `cargo test -p ckc --lib`. | pass | reviewer-14: ckc main.rs is a one-function shim, tests in library modules (par, process, agent_spec, memo). |
| L-harness-4 | A suite that `grep -rl target/release/ckc rust/ckc/tests tests --include=*.rs` lists (or… | fail→fixed fd33a1cf4 | reviewer-14: r14-F22 minor |
| L-harness-5 | `check_mutants` = `ckc check` plants whose first violation precedes the SWI-Prolog stage… | pass | reviewer-14: check_mutants:498,526–614,692–823. Four late rows and script pointers at corpus:44–45. |
| L-harness-6 | `v1_suite` cases materialize at their recording layout… | pass | reviewer-14: v1_suite.rs:17,101,178–205 private fixture layout; Cargo.toml:21–22 opt-level 3. |
| L-harness-7 | Frozen historical bytes stay frozen: a live expectation built on them passes one adapter… | pass | reviewer-14: Read adapter headers and references, ten frozen-page helper files. No historical byte replay run. |
| L-harness-8 | The fenced blocks of REFERENCE § Loading a whole knowledge base run as published:… | pass | reviewer-14: Five block readers traced, oracle takes declaration/tables/check. consumer_recipe:545 bounded_all(20), :560 permits resource shortfall. |
| L-harness-9 | `#[ignore]`d = the manual tier (`ops.md` Step ledger): `id2_unit` P5–P7 (user ruling),… | fail→fixed e035df334 | reviewer-14: r14-F11 minor |
| L-harness-10 | Regeneration: `tests/certify-one/` = `.agent/archive/generators/certify-one-fixtures… | pass | reviewer-14: Generator paths, compiler/UI pin rules and eso:48–50 present. Regeneration not requested. |
| L-harness-11 | A suite that swaps a guideline's table derives its review manifest again before it asks… | pass | reviewer-14: support/review_manifest.rs:6–17 derives manifest. Callers include s1_compiler:696, s2_compiler:553, q13:104, jdg_acceptance:986 equivalent. |
| L-harness-12 | A fixture input ends in `.in`: a tracked `.pl` outside the Prolog inventory reds `ckc… | pass | reviewer-14: Interpreted as Prolog fixtures outside named inventory. 1764 .pl.in and 391 permitted test .pl files (205 queries + 186 UI). |
| L-harness-13 | `c1_surface` + `sup1_surface` share a compiler stage + HEAD clones per process (a `Weak`… | fail→fixed fd33a1cf4 | reviewer-14: r14-F23 minor |
| L-harness-14 | Mutation credit (`.agent/law/late.md` `Engineering`) = `just mutants '<cargo target… | pass | reviewer-14: justfile:1081–1100 recipe uses detached disposable HEAD, default operators and rust-relative files. Manual credit, no mutation campaign. |
| L-harness-15 | Properties (contract `tf`) run through `check(cases, strategy, test)` of… | pass | reviewer-14: tf_harness 7/7. prop.rs:12–44 uses fixed 20261112, bound 10000, no persistence or time limit. |
| L-harness-16 | Generators + port records: `.agent/archive/generators/` (`replay [rev]` →… | fail→fixed fd33a1cf4 | reviewer-14: r14-F24 minor |
| L-lexicon-1 | Clex = `vendor/clex/clex_lexicon.pl` (97,527 facts, verbatim upstream pin 20960a5c;… | fail→fixed fd33a1cf4 | reviewer-14: r14-F12 minor |
| L-lexicon-2 | Clex is authoritative for the words it provides: a ulex entry duplicating one… | pass | reviewer-14: check/lexicon.rs + spec/check.rs:1368,1458,1541; 2,028 entries and 12 shadows. Own and committed negatives. |
| L-lexicon-3 | Ulex `pn_sg/3` WordForm is case-sensitive to the ACE surface. | fail→fixed fd33a1cf4 | reviewer-14: r14-F13 minor |
| L-lexicon-4 | Any `lexicon.ulex` byte change rewrites the ulex digest in every `guideline_document/4`… | pass | reviewer-14: Document check regenerates and compares the complete document. Ulex raw input digest is part of its first record per compiler law. |
| L-ops-1 | Toolchain (dev machines): a system swipl ≠ 11.0.4 → `just swipl` (idempotent,… | pass | reviewer-14: justfile:304–327, ci.yml:161, process.rs:238–290. Verified local 11.0.4 staging via QLF tests; fake SWI termination rc2 observed. |
| L-ops-2 | Rust tooling = `just tools` (sha256-pinned installs into `.toolchain/`; `rust/verus.lock`… | pass | reviewer-14: just tools and rust rules line up, both lock files present. CI parts bootstrap checks passed. |
| L-ops-3 | Deterministic SWI: always `-f none -F none`; writer options explicit. | fail→fixed d1ab27d25 | reviewer-14: r14-F27 minor |
| L-ops-4 | Standing decisive chain = `just gate` (root `justfile`; `.toolchain/bin` on PATH) = `just… | fail→fixed 1bb53c6e8 | reviewer-14: r14-F17 major, r14-F25 major |
| L-ops-5 | Full gate per unit (`.agent/law/late.md` `Gate`) = `just ci <unit>` (CI gate bullet),… | fail→fixed fd33a1cf4 | reviewer-14: r14-F28 minor |
| L-ops-6 | Fast gate (iteration; latency-bounded) = the steps + tests the change reaches,… | pass | reviewer-14: Fast gates mapped to relevant targets. Baseline spec-lint rc0 and SWIPL=/bin/false check printed all four ok lines then rc2 as documented. |
| L-ops-7 | Parts of the corpus chain (contract `inc`): `just guideline <id>` = `ckc check guideline… | pass | reviewer-14: check/mod.rs:52–135 and justfile:1215–1243 match inc D7. ci_parts_run_what_the_gate_runs passed. Combination sentinel rejected. |
| L-ops-8 | Memo (`CKC_MEMO=<absolute dir>`; absent or empty = every run starts): stores the stdout… | fail→fixed fb3395ca9 fd33a1cf4 | reviewer-14: r14-F26 major, r14-F31 minor |
| L-ops-9 | `ckc check` stops at its first violation: repository laws, each guideline's vocabulary… | fail→fixed fd33a1cf4 | reviewer-14: r14-F32 minor |
| L-ops-10 | Commit order: stage before the decisive check (`git ls-files` reads the index: a green… | fail→fixed fd33a1cf4 | reviewer-14: r14-F30 minor |
| L-ops-11 | CI gate (`.agent/law/late.md` `Gate`) = `just ci <unit>` (unit names: main = the unit id… | pass | reviewer-14: just ci-shards returned rust, verify, combination, guideline cdc-2022-opioid. Traced setup and job ledger in justfile:30–113, CI mock and workflow. No remote calls. |
| L-ops-12 | Step ledger (`.agent/law/late.md` `Gate`) = `<git-common-dir>/ckc-gate-ledger.tsv`… | fail→fixed e035df334 | reviewer-14: r14-F11 minor |
| L-ops-13 | Release lines (procedure = `docs/REFERENCE.md` § Releasing; rulings = spec Decisions… | fail→fixed fd33a1cf4 | reviewer-14: r14-F29 minor |
| L-ops-14 | Corpus loop (ruling on `CLAUDE.md` `Session flow` MAINTAIN bodies + `Routing`) = the… | pass | reviewer-14: REFERENCE:1962–1985 Operating, .agent/queue.md, corpus.md:20–23 and agent-law queue control. |
| L-ops-15 | Unit contracts (IMPLEMENT + MAINTAIN): `.agent/contracts/<unit>.md` = testable predicates… | pass | reviewer-14: 110 archive contract files, including 12 m5u*. No live contracts directory at this closed snapshot. Timing of authorship and private links not checked. |
| L-ops-16 | Authority map: simplified overview → root `README.md`; pipeline + audit story →… | pass | reviewer-14: Authority map paths present. git rev-parse refs/tags/legacy resolves 39968a58. No retired code run. |
| L-ops-17 | Scratch/probe work → gitignored `.scratch/`; standalone git ops there set… | fail→fixed fb3395ca9 | reviewer-14: r14-F4 major |
| L-ops-19 | Notation (ruling on `CLAUDE.md` `Authoring` one-token symbols): instruction text uses `→`… | pass | reviewer-14: agent_law::costly_sign checks four signs, skips quoted segments and > lines. Actual agent-law passed. |
| L-ops-20 | Presentation rule (user): durable files read as this project's own findings — reference… | pass | reviewer-14: Judgment on the eight assigned rule texts and named local pointers; historical upstream provenance and user quotations treated as data. |
| L-queries-P1 | Law = the K2/K3 spec (`rust/ckc-spec/src/{engine,answers,trace}.rs`); its four… | pass | reviewer-15: engine.rs:366–485, trace.rs:254,394,631–651, answers.rs:175–207. q7 applies to K3 alone. (6 clauses) |
| L-queries-1 | One schema (c1; identifier 2 on main, contract id2): every question record =… | pass | reviewer-15: 6 committed query sets, fork:4350–4665, vocabulary law b16–18, answers.rs:44–55. (8 clauses) |
| L-queries-2 | Question mode: query sentence law = two-level — post-parse count in a query-only… | fail→fixed fd33a1cf4 | reviewer-15: r15-F8 minor |
| L-queries-3 | Answer (`ckc v1 answer <answer-manifest.tsv> <query-pl>`; rc0 = 2 stdout lines, rc1 =… | pass | reviewer-15: probes.py query: rc0 two lines, malformed rc2 query_file(noncanonical), missing rc2 unreadable. K2 answers.rs, engine.rs. (7 clauses) |
| L-queries-4 | Trace (`ckc v1 trace <answer-manifest.tsv> <query-pl> <answers-pl>`; rc0 = trace artifact… | fail→fixed fd33a1cf4 | reviewer-15: r15-F13 minor |
| L-queries-5 | `tests/queries/` + `guidelines/*/queries/` bytes = committed pins; `ckc check` re-derives… | pass | reviewer-15: documents.rs, queries.rs, query_fixtures.rs, six current query sets, migration scripts present (3 clauses) |
| L-queries-6 | Empty-stderr assertions need a UTF-8 locale (LC_ALL=C adds SWI source-load warnings with… | pass | reviewer-15: probes.py locale: C.UTF-8 rc0, 0 stderr; C rc0, 4323 stderr bytes; identical SHA 72feb427… (1 clauses) |
| L-rust-1 | Direct rust Bash calls (outside `just`, which exports them itself):… | pass | reviewer-14: justfile:8–13, Kani BASE and toolchain defaults test. Direct shell is operator policy; different order noted in notes. |
| L-rust-2 | `just rust` = `fmt-check` → `clippy` → `verify` → `build` → `trust` → `test` → `deny` →… | fail→fixed 1bb53c6e8 | reviewer-14: r14-F17 major |
| L-rust-3 | Workspace: `ckc-spec` (trusted, MAIN-authored, human-read) + `ckc-kernel` (implementation… | pass | reviewer-14: Three members, 2,019 vendor entries, Cargo.lock and config tracked. 40/40 wf_ files have initial role comments. Human-read denotes intended review surface, not completed review. |
| L-rust-4 | `verify` = the canary → `cargo clean` of both crates (cargo can keep an unchanged crate's… | fail→fixed 1bb53c6e8 | reviewer-14: r14-F17 major |
| L-rust-5 | Solver law: a timeout or rlimit change = a proof change, never a retry or a bigger… | n/a | proof-change procedure: Solver budget clauses are methodology, not a numeric cap on source files. No solver work performed. |
| L-rust-6 | Format = `verusfmt --edition 2024` (`just fmt` writes, `fmt-check` grades; rustfmt… | pass | reviewer-14: justfile:566–573 spans four workspace source/test directories, write and --check with edition 2024. Not reformatting checkout. |
| L-rust-7 | Lint = `cargo clippy --workspace --all-targets -- -D warnings`. Kernel-wide allows live… | fail→fixed fd33a1cf4 | reviewer-14: r14-F18 minor |
| L-rust-8 | `ckc trust-audit rust` (`just trust`): escape tokens in workspace members, comments… | pass | reviewer-14: trust-audit rc0: spec=20473 shell=80 assumes=87 deps=ok. trust.rs and 24 trust_battery plants inspected. |
| L-rust-9 | Kernel unit flow (MAIN implements): `wt/<unit>` (ruling on `CLAUDE.md` `Execution` Git:… | pass | reviewer-14: Kernel worktree workflow is procedural. Checked named scan script and zero-stub requirement in gate, not past team actions. |
| L-rust-10 | Bindings: a spec fn that the shell composes through `contract.rs` is constructive… | pass | reviewer-14: Four public exec requires at contract.rs:65,84,107,146 name cells_ok; other requires on proof functions. v1_cli.rs:126–173, certify_cli.rs:454–458 build matching vectors. |
| L-rust-11 | Proof lessons: | pass | reviewer-14: Proof advice checked against ord_map, k2_index and generated k5 examples, not all 266 kernel files. No Verus rerun. |
| L-rust-12 | Clause index (contract `cix3`): `k2_index` gives the engine's `call` its candidates… | fail→fixed fd33a1cf4 | reviewer-14: r14-F19 minor |
| L-spec-lint-P1 | Repository law = `ckc check` agent-law (`check/agent_law.rs`; firing = the `agent-law-*`… | fail→fixed fb3395ca9 fd33a1cf4 | reviewer-14: r14-F4 major, r14-F5 major, r14-F6 minor, r14-F7 minor, r14-F9 minor |
| L-toolchain-1 | Install = `just tools`: every sha256-pinned tool into `.toolchain/` (idempotent;… | pass | reviewer-14: justfile:228–298, recipes:676–820 and tools/eslint lock references. No remote fetch or reinstall. |
| L-toolchain-2 | CI = `.github/workflows/ci.yml` on pushes to `main` + `ci/` (`just ci`, `ops.md`) + PRs… | pass | reviewer-14: ci.yml:3–10,26–346, justfile:105–113,612–633, dependabot.yml:6–18. Five focused recipe checks passed. No remote jobs. |
| L-toolchain-3 | Verifier canary = the first step of `just verify`; `just canary [verus]` grades a… | fail→fixed 1bb53c6e8 | reviewer-14: r14-F17 major |
| L-toolchain-4 | Kani = `just kani` (secondary gate, weekly): `rust/kani/bootstrap.sh` (offline install… | pass | reviewer-14: kani/bootstrap.sh:101–187, ckc-kani-harness/src/lib.rs:6–179 and justfile:1007–1023. No Kani campaign. |
| L-toolchain-5 | Fuzz = `just fuzz [<seconds>] [<target>…]` (secondary gate, weekly; contract `fz`):… | pass | reviewer-14: 11 readers, 11 seed dirs, 12 targets incl planted; readers inventory passed. No fuzz campaign. |
| L-toolchain-6 | Dependency policy = `rust/deny.toml` (advisories; licenses `Apache-2.0 ¦ Apache-2.0 WITH… | fail→fixed fd33a1cf4 | reviewer-14: r14-F20 minor |
| L-toolchain-7 | Bumps, one recipe per pin kind (its comment lists the rows it derives): crate = `just… | fail→fixed fd33a1cf4 | reviewer-14: r14-F1 minor |
| L-toolchain-8 | Recipe law; check = `rust/ckc/tests/recipes.rs` (each recipe through the real `just` over… | fail→fixed fd33a1cf4 | reviewer-14: r14-F2 minor |
| L-toolchain-9 | Scans, each with a red input that must fail in every run: secrets = gitleaks over the… | fail→fixed 1bb53c6e8 | reviewer-14: r14-F3 major, r14-F10 minor |
| L-ui-P1 | Live law = docs/REFERENCE.md § Reviewer interface + `.claude/rules/clinician-design.md` +… | pass | reviewer-15: REFERENCE:210–369, clinician design, ui.rs, k5_sound.rs, m5u5 R84; specific conflicts below. (3 clauses) |
| L-ui-1 | `ckc ui serve¦render¦check¦request¦copy-check` (`rust/ckc/src/ui/`): std `TcpListener` on… | pass | reviewer-15: mod.rs dispatch, serve.rs:244, pages.rs:115–325,540–553, request.rs:260–384. 497-page check rc0. (9 clauses) |
| L-ui-2 | Committed-corpus law: the reviewer surface reads HEAD, never the working tree… | pass | reviewer-15: corpus.rs:39–138, request.rs:180–187,260–350, intake.rs:39–45. Git fixtures and site_acceptance. (10 clauses) |
| L-ui-3 | Session (contract `.agent/archive/contracts/sec7.md`, user ruling R1 of… | pass | reviewer-15: serve.rs:13–22,149–178,198–223,244–284; open.rs, common.rs:68–86, ui.rs:2532–2592; committed socket tests inspected only. (16 clauses) |
| L-ui-4 | Rendered commit (review custody): document pages carry hidden `commit` = the snapshot… | pass | reviewer-15: ui.rs:2255+,2315,2448–2463; request.rs:189–246; corpus.rs:124–145; ui_commit 16 named contract tests. (6 clauses) |
| L-ui-5 | Ledger write (contract `.agent/archive/contracts/pdl.md`): a POST whose path names a… | pass | reviewer-15: request.rs:315–382,401–510, corpus.rs:100–125, intake.rs:339–377/515, ui.rs:334,1948,2446–2492. (10 clauses) |
| L-ui-6 | Bundle v3 (contract vbd; user ruling: a decision covers the passage, its coverage row,… | fail→fixed fd33a1cf4 | reviewer-15: r15-F12 minor, r15-F17 minor |
| L-ui-7 | Copy law: every fixed string the interface can emit lives in the kernel copy registry… | pass | reviewer-15: copy_registry suite 4/4, 12 copy-check pins ran. ui.rs:2889–2933/3392–3429; pages.rs:328–411; k5_sound_registry:12532. (10 clauses) |
| L-ui-8 | Highlight: artifact `guidelines/<gid>/align/<docid>.tsv` rows `group	side(src¦ace)	start… | fail→fixed fd33a1cf4 | reviewer-15: r15-F11 minor |
| L-ui-9 | Word meanings + reading words (contract `.agent/archive/contracts/ur.md`; Decisions… | fail→fixed fd33a1cf4 | reviewer-15: r15-F15 minor, r15-F18 minor |
| L-ui-10 | Contrast law (`.agent/law/design.md` quality floor; `clinician-design.md` high-contrast… | fail→fixed 315243e0d | reviewer-15: r15-F16 major |
| L-ui-11 | Superseded statements (contract `.agent/archive/contracts/sup4.md`; Decisions… | pass | reviewer-15: ui.rs:1469–1569, 1910; k5_superseded and k5_sound_superseded; pages.rs:465–495,567+, SUP4 cases, 6 rows. (9 clauses) |
| L-ui-12 | Phone layout (n22): page head = charset meta → `<meta name="viewport"… | pass | reviewer-15: frame ui.rs:722–733 + CSS:630. justfile:1112–1169. Node CDP mock 4/4, shard mock 11/11 passed; real phone/browser not run. (11 clauses) |
| L-ui-13 | Separators (n23, user ruling replacing the generated ` · ` / ` — ` defaults): copy entry… | pass | reviewer-15: Registry indexes confirmed from copy_table! at ui.rs:2933; n23_separators U1–U7. (7 clauses) |
| L-ui-14 | Fixture harness = `rust/ckc/tests/ui_fixtures.rs` over `tests/ui/{red,green}/` (86 red +… | pass | reviewer-15: 108 case.tsv files, 253 command rows (152 request, 77 check, 22 render, 2 other); 13 assertion files, 122 rows. 12 copy fixtures replayed. (8 clauses) |
| L-ui-15 | AM6 hazard: regenerating goldens from the current binary rewrites case-authored pins to… | pass | reviewer-15: Process-only instruction. No golden regeneration performed; UR P7 checks replay against frozen inputs. (2 clauses) |
| L-vendor-1 | Fork edits: a modified upstream file needs a prominent in-file notice — GPL-3.0 §5(a) via… | pass | reviewer-14: fork.rs:14–274, both PROVENANCE files, ci.yml:91,171. Short check: 2 trees, 2 modified files. No external upstream comparison. |

### Closing review

Check set fixed before the read: every hunk of `b411da2e9..d1ab27d25` (the unit's commits in their first state) against its class, contract `rvk` + the lenses above; every finding rerun by MAIN, fixed + its acceptance check green.

| id | check | verdict | evidence |
|---|---|---|---|
| Z20-1 | E1 messages + refusals of the tokenizer | pass | reviewer-20 |
| Z20-2 | E2 one sentence a line (compiler + driver) | fail→fixed d1ab27d25 | reviewer-20: r20-F6 minor |
| Z20-3 | E4 grade for every entity | pass | reviewer-20 |
| Z20-4 | E5 scope denial through a count | pass | reviewer-20 |
| Z20-5 | E6 reversed bound under odd negations (compiler, specification, kernel, schema.pl, bench/oracle copies) | fail→fixed d1ab27d25 | reviewer-20: r20-F1 minor |
| Z20-6 | E7 nested conditions at most 64 | pass | reviewer-20 |
| Z20-7 | E8 driver atom spelling | pass | reviewer-20 |
| Z20-8 | E9 rational() by unification | pass | reviewer-20 |
| Z20-9 | E10 archive load line | pass | reviewer-20 |
| Z20-10 | E11 fork cleanup: same behavior | pass | reviewer-20 |
| Z20-11 | C1 lexicon line law | fail→fixed d1ab27d25 | reviewer-20: r20-F4 major |
| Z20-12 | C2 word_rows frame nouns | pass | reviewer-20 |
| Z20-13 | C3 + C4 records page ids, links, fragment check | pass | reviewer-20 |
| Z20-14 | C5 records cells wrap + phone probe | pass | reviewer-20 |
| Z20-15 | C6 + S5 kernel cleanup: same behavior, no lost guarantee | fail→fixed d1ab27d25 | reviewer-20: r20-F5 minor |
| Z20-16 | S1 term size bound (program + gate stores) | pass | reviewer-20 |
| Z20-17 | S3 reject position of truncated files | pass | reviewer-20 |
| Z20-18 | S2 + S4 texts match the code | pass | reviewer-20 |
| Z20-19 | spec text readable + minimal: each changed ckc-spec function says what its contract clause means; each changed contract.rs ensures not hollow | fail→fixed d1ab27d25 | reviewer-20: r20-F1 minor, r20-F4 major |
| Z20-20 | tests: rvk_custody + rvk_emission + changed suites can fail, expected values independent; frozen-byte adapters map only what the contract changed | fail→fixed d1ab27d25 | reviewer-20: r20-F4 major |
| Z20-21 | commit 6168b54be probes under the wall | pass | reviewer-20 |
| Z20-22 | commit 22e6f7d55 bench tools + bench_run | fail→fixed 22e6f7d55 | reviewer-20: r20-F3 minor |
| Z20-23 | commit 4a44bea2b server error cause | fail→fixed 4a44bea2b | reviewer-20: r20-F2 minor |
| Z20-24 | docs + rules text changed in the diff true, plain, no origin story | fail→fixed d1ab27d25 | reviewer-20: r20-F1 minor, r20-F5 minor, r20-F6 minor |
| Z21-1 | 8b8ae6c9c cli(rvw): correctness + altitude (C, A) | fail→fixed 4bb87215a | reviewer-21: r21-F1 minor |
| Z21-2 | 8b8ae6c9c cli(rvw): claims + checks | fail→fixed 4bb87215a | reviewer-21: r21-F1 minor |
| Z21-3 | ea94255bc bench(rvw): correctness + altitude (C, A) | fail→fixed 22e6f7d55 | reviewer-21: r21-F2 major |
| Z21-4 | ea94255bc bench(rvw): claims + checks | fail→fixed 22e6f7d55 | reviewer-21: r21-F2 major, r21-F3 major |
| Z21-5 | 315243e0d ui(rvw): correctness + altitude (C, A) | fail→fixed 732192743 | reviewer-21: r21-F4 minor, r21-F5 minor |
| Z21-6 | 315243e0d ui(rvw): claims + checks | fail→fixed 732192743 | reviewer-21: r21-F4 minor, r21-F5 minor |
| Z21-7 | fb3395ca9 check(rvw): correctness + altitude (C, A) | fail→fixed 732192743 e31fb1347 62edcd5a9 | reviewer-21: r21-F6 minor, r21-F17 minor, r21-F18 major |
| Z21-8 | fb3395ca9 check(rvw): claims + checks | fail→fixed 732192743 e31fb1347 62edcd5a9 | reviewer-21: r21-F6 minor, r21-F17 minor, r21-F18 major |
| Z21-9 | 1bb53c6e8 just(rvw): correctness + altitude (C, A) | fail→fixed 732192743 | reviewer-21: r21-F7 major, r21-F8 major |
| Z21-10 | 1bb53c6e8 just(rvw): claims + checks | fail→fixed 732192743 0941a34f1 | reviewer-21: r21-F7 major, r21-F8 major, r21-F12 minor |
| Z21-11 | e035df334 tests(rvw): correctness + altitude (C, A) | fail→fixed e31fb1347 | reviewer-21: r21-F10 minor, r21-F11 minor, r21-F15 major |
| Z21-12 | e035df334 tests(rvw): claims + checks | fail→fixed e31fb1347 | reviewer-21: r21-F10 minor, r21-F11 minor, r21-F15 major |
| Z21-13 | fd33a1cf4 docs(rvw): correctness + altitude (C, A) | fail→fixed 0941a34f1 62edcd5a9 | reviewer-21: r21-F9 minor, r21-F12 minor, r21-F13 minor, r21-F14 minor, r21-F18 major |
| Z21-14 | fd33a1cf4 docs(rvw): claims + checks | fail→fixed 0941a34f1 62edcd5a9 | reviewer-21: r21-F9 minor, r21-F12 minor, r21-F13 minor, r21-F14 minor, r21-F18 major |
| Z21-15 | 94e32f38c ui(rvw): correctness + altitude (C, A) | pass | reviewer-21 |
| Z21-16 | 94e32f38c ui(rvw): claims + checks | pass | reviewer-21 |
| Z21-17 | 312ce4b8b just(rvw): correctness + altitude (C, A) | fail→fixed 0941a34f1 | reviewer-21: r21-F16 minor |
| Z21-18 | 312ce4b8b just(rvw): claims + checks | fail→fixed 0941a34f1 | reviewer-21: r21-F12 minor, r21-F16 minor |
| Z21-19 | 77d8d5479 tests(rvw): correctness + altitude (C, A) | pass | reviewer-21 |
| Z21-20 | 77d8d5479 tests(rvw): claims + checks | pass | reviewer-21 |
| Z21-21 | docs/REFERENCE.md + README.md as changed: every changed sentence against the program (S) | fail→fixed 0941a34f1 | reviewer-21: r21-F13 minor, r21-F14 minor |
| Z21-22 | .claude/rules/*.md as changed: every changed sentence against tree + law (`Authoring`, no origin story) (S, L) | fail→fixed 732192743 0941a34f1 e31fb1347 62edcd5a9 | reviewer-21: r21-F4 minor, r21-F5 minor, r21-F9 minor, r21-F10 minor, r21-F11 minor, r21-F12 minor, r21-F17 minor, r21-F18 major |
| Z21-23 | cleanup: rebuilt helpers, dead code, duplicates introduced by the ten commits (K) | pass | reviewer-21 |

### Findings

Each finding of the 15 readers (`r<reader>-F<n>`): the first sentence of its statement, at the target commit; what the fix does = the named commit.

| id | severity | place | finding | fix |
|---|---|---|---|---|
| r1-F1 | major | `docs/REFERENCE.md:1934` | “`ckc v1 model` then refuses it for every patient.” is false for a direct positive recursion. | fd33a1cf4 |
| r1-F2 | minor | `rust/ckc-spec/src/compare.rs:194` | The published comparison built-ins raise instead of failing on a zero-arity compound count in SWI-Prolog 11.0.4. | d1ab27d25 |
| r1-F3 | minor | `docs/REFERENCE.md:1665` | “any of the 20 semantic predicates” understates the public vocabulary. | fd33a1cf4 |
| r1-F4 | major | `rust/ckc-kernel/src/wf_terms.rs:817` | The model checker verifies a 1,048,604-byte fact instead of returning resource(term_size). | d1ab27d25 |
| r1-F5 | minor | `rust/ckc-kernel/src/k2_engine.rs:3421` | Remove the two unused private executable helpers max_var_prefix and map_child_roots, the node_var_count spec used only by the former, and the uncalled proof helpers in the search output (none is a broadcast rule or … | d1ab27d25 |
| r1-F6 | major | `docs/REFERENCE.md:639` | “or misattributed payload therefore” and “Manifest rows bind product to” imply that the row’s file pair is checked. | fd33a1cf4 |
| r1-F7 | minor | `docs/REFERENCE.md:589` | “the offending clause's own `sentence(DocId, S)`” does not describe the recursion diagnostic. | fd33a1cf4 |
| r1-F8 | minor | `rust/ckc-kernel/src/v1_term_impl.rs:21775` | The canonical reader and term printer each carry the same decimal comparator, its decimal model and long proof chain, plus ASCII atom classification. | d1ab27d25 |
| r1-F9 | minor | `rust/ckc-kernel/src/mc_safe.rs:984` | safe_clause_exec and question_check maintain two equal Vec<bool> values (bv and binders). | d1ab27d25 |
| r2-F1 | minor | `docs/REFERENCE.md:1934` | “ckc v1 model` then refuses it for every patient.” is false for a positive left-recursive clause. | fd33a1cf4 |
| r2-F2 | minor | `docs/REFERENCE.md:639` | “misattributed payload therefore” and “Manifest rows bind product to” imply a row-level provenance check. | fd33a1cf4 |
| r2-F3 | minor | `guidelines/schema.pl:7` | SWI-Prolog 11.0.4 throws on zero-arity compound input bad() to any of the four numeric built-ins. | d1ab27d25 |
| r2-F4 | minor | `docs/REFERENCE.md:1665` | The statement “20 semantic predicates” is stale. | fd33a1cf4 |
| r2-F5 | major | `rust/ckc-kernel/src/wf_terms.rs:817` | The patient-answer kernel charges every atom as size 1, no matter how many bytes it prints. | d1ab27d25 |
| r2-F6 | minor | `rust/ckc-kernel/src/k2_engine.rs:3421` | Delete max_var_prefix and map_child_roots. | d1ab27d25 |
| r2-F7 | minor | `rust/ckc-kernel/src/mc_safe.rs:984` | safe_clause_exec and question_check rewalk every successful positive literal to maintain a second variable-flag vector equal to the first. | d1ab27d25 |
| r2-F8 | minor | `rust/ckc-kernel/src/v1_term_impl.rs:19578` | A truncated document points at its valid header instead of EOF. | d1ab27d25 |
| r2-F9 | major | `rust/ckc-spec/src/trace.rs:767` | Specification issue, NOT a false answer observed. | d1ab27d25 |
| r2-F10 | minor | `rust/ckc-kernel/src/v1_term_impl.rs:21466` | The reader rebuilds 366 lines of decimal comparison and its proofs byte-for-byte from k2_term.rs:1460–1767,1864–1921. | d1ab27d25 |
| r2-F11 | minor | `docs/REFERENCE.md:589` | “is the offending clause's own `sentence(DocId, S)`” is not generally true. | fd33a1cf4 |
| r3-F1 | minor | `rust/ckc-spec/src/check.rs:12` | The K4 trusted-spec header says the review bundle binds “retained clause lines”. | d1ab27d25 |
| r3-F2 | minor | `docs/REFERENCE.md:245` | The reference promises exact hover/click identification for every highlight. | fd33a1cf4 |
| r3-F3 | minor | `rust/ckc-spec/src/ui.rs:3565` | ECorpus is no longer passed to any function. | d1ab27d25 |
| r3-F4 | major | `rust/ckc-spec/src/check.rs:1387` | `entry_of` does not parse Prolog atoms. Unquoted `patients`, quoted `'patients'` with an unquoted lemma, and ` patients` after `(` are the same surface in SWI. | d1ab27d25 |
| r3-F5 | minor | `rust/ckc-spec/src/ui.rs:1071` | A mixed valid ledger yields “Each version links to the stored version of the text that the reviewer read.” The version cells of rows with an empty commit carry no link. | d1ab27d25 |
| r3-F6 | minor | `rust/ckc-kernel/src/k5_payload.rs:98` | K5 reimplements selection of the coverage file, locator and ordinal instead of using K4’s existing verified selection. | d1ab27d25 |
| r3-F7 | minor | `.agent/archive/generators/k5-sound-registry:71` | The generator always prints local_window_modules=47 even though the current output contains 52. | d1ab27d25 |
| r4-F1 | minor | `.agent/archive/generators/k5-sound-registry:71` | The generator prints "local_window_modules=47" while writing 52 local window modules. | d1ab27d25 |
| r4-F2 | minor | `rust/ckc-spec/src/check.rs:12` | The trusted header says a decision binds "retained clause lines". | d1ab27d25 |
| r4-F3 | major | `rust/ckc-spec/src/check.rs:1387` | K4 accepts an unruled Clex shadow when only the surface is quoted. | d1ab27d25 |
| r4-F4 | minor | `rust/ckc-spec/src/ui.rs:3565` | Remove the unused ECorpus + View and its re-export (the index now takes IndexRows), check::bytes_result and align::wellformed. | d1ab27d25 |
| r4-F5 | minor | `rust/ckc-spec/src/ui.rs:1074` | The decision records page says “Each version links to the stored version of the text that the reviewer read.” when even one decision has a commit. | d1ab27d25 |
| r4-F6 | minor | `rust/ckc-spec/src/ui.rs:1045` | For a legal docid main, the record section uses id="main" just like the page container. | d1ab27d25 |
| r4-F7 | minor | `rust/ckc-spec/src/ui.rs:1171` | The guide promises pointer emphasis and click isolation on every highlighted link. | fd33a1cf4 |
| r4-F8 | major | `rust/ckc-spec/src/check.rs:1221` | A nonempty ledger row with no ace_commit can count as Approved in a Git checkout. | fb3395ca9 |
| r4-F9 | minor | `rust/ckc-kernel/src/k5_form.rs:340` | The page code reimplements K4 helpers with the same specification: two loops for 64/40 hex digits instead of k4_scalar::hex(s,n); | d1ab27d25 |
| r4-F10 | minor | `rust/ckc-kernel/src/k4_lexdata.rs:219` | For each shadow lookup, key re-splits, trims, filters and normalizes all of Clex even though check already has all of those rows. | d1ab27d25 |
| r5-F1 | major | `vendor/ape/prolog/ace_to_pl.pl:2036` | The document path accepts balanced sentence/line drift. | d1ab27d25 |
| r5-F2 | minor | `vendor/ape/prolog/ace_to_pl.pl:3020` | The fork defines the same 11-entry anchor traversal vocabulary twice (anchor_carrier/2 and da2_carrier/2). | d1ab27d25 |
| r5-F3 | blocker | `rust/ckc-spec/src/emit.rs:2795` | A copied typographic minus (U+2212) vanishes, and a percent separated by a space vanishes too. | d1ab27d25 |
| r5-F4 | major | `rust/ckc/prolog/drs_dump.pl:46` | A valid UTF-8 ulex noun éclair compiles to an accepted schema document, but the driver prints the atom bare both in the token list and DRS. | d1ab27d25 |
| r5-F5 | minor | `rust/ckc-spec/src/emit.rs:3774` | Unstated curry depth limit: at 66 nested ifs the fork successfully curries and proves one valid rule while the specification stops after 64 steps, feeds a remaining implication to the condition flattener, and rejects … | d1ab27d25 |
| r5-F6 | minor | `rust/ckc-kernel/src/m6_numeral.rs:636` | Three private functions have no callers. Delete shifted_zero and int_shift (old integer arithmetic) at 636–710 plus copy_projections in m6_witness.rs:1406. | d1ab27d25 |
| r5-F7 | major | `rust/ckc-spec/src/emit.rs:2104` | A qualified prohibition satisfies an unqualified prohibition in a compiled rule condition. | deferred (`.agent/deferred.md` Denials with a detail) |
| r5-F8 | major | `rust/ckc-spec/src/emit.rs:2432` | Threshold inclusion is applied in the wrong direction under classical negation. | d1ab27d25 |
| r5-F9 | major | `rust/ckc-spec/src/emit.rs:4089` | The scope check does not see a negation wrapped by an upper-bound condition list. | d1ab27d25 |
| r6-F1 | major | `rust/ckc-spec/src/emit.rs:4817` | Two total parsed sentences and two input lines do not imply one sentence per line. | d1ab27d25 |
| r6-F2 | major | `rust/ckc-spec/src/emit.rs:1948` | A cat is a preferred animal. produces a preference for cat even though preferred is an attributive modifier on the animal entity. | ruled: no defect |
| r6-F3 | minor | `rust/ckc-spec/src/emit.rs:1982` | A plan is a recommendation. with strength recommendation strong emits the grade. | d1ab27d25 |
| r6-F4 | minor | `vendor/ape/prolog/ace_to_pl.pl:3020` | The exact 11-row DRS carrier table appears twice and tests the same grammar. | d1ab27d25 |
| r6-F5 | minor | `rust/ckc/prolog/drs_dump.pl:36` | The trusted driver emits a dump the certifier rejects for an otherwise canonical product. | d1ab27d25 |
| r6-F6 | minor | `docs/REFERENCE.md:1309` | “The built-ins stand after all other” conditions of the rule is false for final clause order. | fd33a1cf4 |
| r6-F7 | minor | `docs/REFERENCE.md:1013` | The promised anchor_shape reject (“the anchor is itself a time quantity or a frame”) is not universal. | fd33a1cf4 |
| r6-F8 | major | `rust/ckc-spec/src/emit.rs:4094` | A scoped document silently treats “Exactly 2 recommendations do not apply.” and a rule ending “then at most 2 recommendations do not apply to the cat.” as ordinary facts/rules. | d1ab27d25 |
| r6-F9 | minor | `docs/REFERENCE.md:1409` | “and prepositional phrases whose objects come from the condition.” is narrower than the certified language. | fd33a1cf4 |
| r6-F10 | major | `rust/ckc-spec/src/emit.rs:2704` | A reviewer reads Y = X * −2. (U+2212 MINUS SIGN). | d1ab27d25 |
| r6-F11 | minor | `rust/ckc-kernel/src/m6_numeral.rs:636` | Delete shifted_zero and int_shift (m6_numeral.rs:635–711) and copy_projections (m6_witness.rs:1406). | d1ab27d25 |
| r6-F12 | minor | `rust/ckc-spec/src/emit.rs:3774` | A valid 66-antecedent curried rule passes the compiler and its proof, then fails kernel certification as condition_shape. | d1ab27d25 |
| r7-F1 | minor | `rust/ckc/src/check/front.rs:339` | A working ./swipl passes the version probe and warm memo but fails during cold stage creation. | fb3395ca9 |
| r7-F2 | minor | `rust/ckc/src/check/documents.rs:73` | An export succeeds with a tab in its destination but the resulting manifest is not usable by the very next prescribed command. | fb3395ca9 |
| r7-F3 | major | `rust/ckc/src/check/coverage.rs:49` | A locator-less source with one payload can be counted as two regions with pending=0. | fb3395ca9 |
| r7-F4 | major | `rust/ckc/src/check/coverage.rs:41` | The working-tree check accepts a hidden character in the source passage, coverage section or census disposition once the manifest is current. | fb3395ca9 |
| r7-F5 | minor | `rust/ckc/src/check/lexicon.rs:6` | Removing the last lexicon leaves all shadow rulings stale but the gate green. | fb3395ca9 |
| r7-F6 | major | `rust/ckc/src/check/cycle.rs:450` | The declared prohibition of time conditions in a formula rule does not fire if the time test is under does not provably. | fb3395ca9 |
| r7-F7 | major | `rust/ckc/src/check/pipeline_release.rs:455` | A tracked Prolog document of a redistributable guideline can disappear from the exported knowledge base. | fb3395ca9 |
| r7-F8 | major | `rust/ckc/src/check/front.rs:148` | A SWIPL replacement after the parser build can cause a successful dump under a new executable to be stored under the old executable’s key. | fb3395ca9 |
| r7-F9 | minor | `rust/ckc/src/check/pipeline_release.rs:152` | The date grammar for rights rows rebuilds the Gregorian calendar logic in fork::iso_date. | fb3395ca9 |
| r7-F10 | major | `rust/ckc/src/check/compendium/mod.rs:174` | An organization line missing its trailing pipe disappears on compendium apply even if the evidence contains no entries. | fb3395ca9 |
| r7-F11 | minor | `docs/REFERENCE.md:2123` | The Export section erases four exceptions. | fd33a1cf4 |
| r8-F1 | major | `rust/ckc/src/lib.rs:28` | A nonempty verified list can disappear entirely, yet the CLI reports success. | 8b8ae6c9c |
| r8-F2 | minor | `rust/ckc/src/align_cli.rs:64` | An I/O failure publishing a valid alignment panics (exit 101) instead of returning the alignment loader’s I/O status. | 8b8ae6c9c |
| r8-F3 | minor | `rust/ckc/src/lib.rs:44` | Both audit forms accept extra operands. A malformed --write invocation actually replaces pins at the first operand, silently ignoring the extra workspace name. | 8b8ae6c9c |
| r8-F4 | minor | `rust/ckc/src/trust.rs:491` | The trust manifest omits newly added non-.rs files in the trusted specification source tree, despite both contract and scanner header saying every file. | 8b8ae6c9c |
| r8-F5 | minor | `rust/ckc/src/trust.rs:425` | The rebaseline and check paths copy the same Cargo.lock parser (even the exact syntax probes) rather than sharing it. | 8b8ae6c9c |
| r8-F6 | major | `rust/ckc/src/bench/run.rs:287` | A missing answer file can still time and verify as a new warm answer. | ea94255bc |
| r8-F7 | major | `rust/ckc/src/bench/run.rs:132` | Warm runs ignore stderr and trailing stdout. | ea94255bc |
| r8-F8 | major | `rust/ckc/src/bench/grade.rs:88` | A run with an explicit miss can be declared a pass, or a replaceable void. | ea94255bc |
| r8-F9 | major | `rust/ckc/src/bench/grade.rs:236` | Remove every harness record, including the series header. | ea94255bc |
| r8-F10 | minor | `tools/sb-series:101` | A failed git status can certify `clean ok`. | ea94255bc |
| r8-F11 | major | `tools/sb-run-manifest-oracle.pl.in:39` | The reference model generator aborts on the published loading recipe. | ea94255bc |
| r8-F12 | major | `tools/sb-run-manifest-oracle.pl.in:49` | q-all silently omits a nested should/must/may context. | ea94255bc |
| r8-F13 | minor | `rust/ckc/src/bench/generate.rs:778` | The API comment claims grade recomputes the identity from identities.tsv. | ea94255bc |
| r8-F14 | major | `rust/ckc/src/bench/run.rs:80` | The run identifies patient A and then actually measures patient B if the file changes during load. | ea94255bc |
| r8-F15 | minor | `rust/verus-canary/run.sh:51` | The canary can silently skip regression fixtures. | ea94255bc |
| r8-F16 | minor | `rust/ckc/src/fuzz.rs:59` | Remove the second unconditional check of the same bytes in the Prolog fuzz target. | ea94255bc |
| r8-F17 | minor | `rust/ckc/src/bench/run.rs:82` | An instance generated and replay-checked successfully fails to load in bench run solely because one directory above it is named copies. | ea94255bc |
| r9-F1 | major | `rust/ckc/src/ui/corpus.rs:49` | A checkout whose basename ends in a space is a real Git toplevel. | 315243e0d |
| r9-F2 | major | `rust/ckc-spec/src/ui.rs:512` | A valid decision with a single unbroken 120-character comment records (303) and passes ui check, but makes its records page fail the release phone-layout gate. | d1ab27d25 |
| r9-F3 | major | `tools/ui-reading-probe.mjs:99` | The reading probe passes all 98 transitions with the entire reading paragraph hidden on all three rendered fixture pages. | 315243e0d |
| r9-F4 | major | `tools/ui-mobile-probe.mjs:26` | Replacing the phone table scroll box’s overflow-x:auto with hidden makes its off-screen cells unreachable by touch, yet the layout probe still passes the one wide table. | 315243e0d |
| r9-F5 | minor | `rust/ckc/src/ui/fresh.rs:22` | The shell rebuilds the coverage source classification in the POST derivation. | 315243e0d |
| r9-F6 | major | `justfile:1035` | With no CKC_BIN, a failed nested just build is ignored. | 1bb53c6e8 |
| r9-F7 | major | `justfile:1191` | The local byte-stability check accepts newly created compiler output. | 1bb53c6e8 |
| r9-F8 | minor | `justfile:152` | _timed exits zero and prints total ok when neither the header nor any row can be written to the requested step ledger. | 1bb53c6e8 |
| r9-F9 | minor | `justfile:1240` | A single argument containing an unknown id “alpha beta” is split into two valid ids, indistinguishable from two separate arguments. | 1bb53c6e8 |
| r9-F10 | major | `justfile:929` | A second, compatible requirement masks a stale exact member pin. | 1bb53c6e8 |
| r9-F11 | minor | `justfile:864` | With an intact final tools.lock record but no final LF, the weekly check ignores that tool. | 1bb53c6e8 |
| r9-F12 | minor | `docs/REFERENCE.md:245` | The reference promises exact hover and click emphasis on any highlight. | fd33a1cf4 |
| r9-F13 | minor | `tools/cdp-pipe.mjs:57` | A syntactically valid JSON object that is not a CDP message is silently treated as an event. | 315243e0d |
| r9-F14 | minor | `tools/cdp-pipe-test.mjs:26` | The split UTF-8 control keeps reading requests and answers Browser.close as another split message. | 315243e0d |
| r9-F15 | minor | `tools/ui-mobile-probe.mjs:87` | A missing input directory is reported as rc 1 (bad page) with an uncaught Node stack trace, although no page loaded. | 315243e0d |
| r9-F16 | minor | `README.md:187` | The local gate is documented as running every per-push CI check. | fd33a1cf4 |
| r9-F17 | minor | `justfile:36` | The CI preflight accepts a working tree with a new untracked file under a valid Git display preference. | 1bb53c6e8 |
| r10-F1 | minor | `tests/dc-contract/base.rs:360` | Duplicated DRS projection for CS1 and DC: 761 unchanged lines out of 766, including split, parse, flatten, refs and expand. | e035df334 |
| r10-F2 | major | `rust/ckc/tests/imp_acceptance_ta.rs:20` | The D4/D6 rejection oracle accepts any rc 1/2 stderr containing a planted id except usage/check_load. | e035df334 |
| r10-F3 | minor | `tests/id2-unit/recipe.rs:84` | The Prolog catcher binds the thrown term to its expected value instead of comparing them. | e035df334 |
| r10-F4 | minor | `tests/id2-unit/inventory.rs:372` | ID2 P3 accepts a nonexistent runnable representative. | e035df334 |
| r10-F5 | major | `rust/ckc/tests/s1_compiler.rs:803` | An unrecognized group key silently removes all the cases for a claimed predicate without changing either baseline census. | e035df334 |
| r10-F6 | minor | `rust/ckc/tests/ws_controls.rs:124` | The test that mutates a copied fork cleans up only on the success path before its final assertions. | e035df334 |
| r10-F7 | major | `tests/sgw/census.rs:158` | The census excludes every path containing /queries/, including compiled fixture documents underneath tests/queries. | e035df334 |
| r10-F8 | minor | `tests/compiler-guards/frame-nonbinding.pl.in:14` | The only malformed frame has all four fields unbound. | fb3395ca9 |
| r10-F9 | minor | `tests/cs0/common.rs:108` | CS0 writes live generated documents, manifests and questions under the tracked fixture folder. | e035df334 |
| r10-F10 | minor | `tests/nt1/codec.rs:40` | Unreachable improper-list generator. The ten leaves and 0..30 domain make i/leaves.len() at most 2, so the loop visits levels 0 and 1 only. | e035df334 |
| r11-F1 | minor | `rust/ckc/tests/consumer_recipe.rs:545` | Two plain-search controls exhaust the same open should goal over the same corpus + dose patient under the same 20 s limit. | e035df334 |
| r11-F2 | minor | `rust/ckc/tests/cix_cli.rs:138` | The eleven named subsets run the same rows as a12 with the same run() oracle; | e035df334 |
| r11-F3 | minor | `rust/ckc/tests/display.rs:112` | DSP P1 silently drops the empty-stdout requirement for combination-check. | e035df334 |
| r11-F4 | minor | `rust/ckc/tests/combination.rs:32` | A successful run leaks the entire compiled repository and its memo until a later run happens to collect it. | fb3395ca9 |
| r11-F5 | minor | `tests/bench-run/mock.py:11` | Delete tests/bench-run/mock.py and server.py (243 lines total). | ea94255bc |
| r11-F6 | major | `rust/ckc/tests/combination.rs:388` | P5 checks manifest bytes, aggregate meter, nonempty target and failure cases. | fb3395ca9 |
| r11-F7 | minor | `rust/ckc/tests/bench_run.rs:365` | The short-list check accepts an empty log and successful exit. | ea94255bc |
| r11-F8 | minor | `rust/ckc/tests/bench_grade.rs:594` | “every_pinned_answer_is_compared” checks 75 representatives, not all 1,011 pinned calls. | ea94255bc |
| r11-F9 | minor | `rust/ckc/tests/sb_oracle.rs:292` | The documented one-case selector requires one match in each of ten families. | ea94255bc |
| r11-F10 | major | `rust/ckc/tests/imp_acceptance_model.rs:505` | Every A3/A6 refusal test can pass without loading any program. | e035df334 |
| r11-F11 | minor | `rust/ckc/tests/imp_acceptance_model.rs:184` | The published recipe’s fifth block is removed and never executed on an imp_acceptance_model recipe load. | e035df334 |
| r11-F12 | minor | `rust/ckc/tests/imp_acceptance_model.rs:159` | The full CDC load still goes in one SWI -g argument in two suites. | e035df334 |
| r11-F13 | major | `rust/ckc/tests/wf-cli/program.rs:410` | The warm recovery test reuses the same output filename and same small patient around a table-memory error. | e035df334 |
| r11-F14 | minor | `rust/ckc/tests/bench_gen.rs:223` | The specific canonical-document check accepts 15 paths including a query in place of a document. | ea94255bc |
| r11-F15 | minor | `rust/ckc/tests/tf_harness.rs:222` | The bypass scan allows a suite to make a runner with the environment-sensitive default configuration: TestRunner::new(Default::default()). | e035df334 |
| r11-F16 | minor | `rust/ckc/tests/kani_constants.rs:54` | digest_literals takes the first 64 bytes after b" without finding the closing quote. | e035df334 |
| r11-F17 | minor | `rust/ckc/tests/v1_suite.rs:116` | The fixture materializer copies 39 trace files that no command receives. | e035df334 |
| r11-F18 | minor | `rust/ckc/tests/cli.rs:308` | Two tests fail only because their temporary directory contains a space. | 8b8ae6c9c |
| r12-F1 | blocker | `rust/ckc/tests/check_mutants.rs:147` | The first committed review batch breaks the gate. | fb3395ca9 |
| r12-F2 | major | `rust/ckc/tests/memo.rs:413` | The shard-list test reads the live checkout but expects the inventory to be exactly cdc-2022-opioid, and treats that singleton as the entire correct list. | fb3395ca9 |
| r12-F3 | minor | `rust/ckc/tests/ui_contrast.rs:141` | Contrast census grades inherited mark text against two constants, not the actual foreground. | 315243e0d |
| r12-F4 | minor | `rust/ckc/tests/align_probes.rs:153` | A duplicate ID can replace the Unicode case and leave the suite green even with that case’s expected bytes corrupted. | e035df334 |
| r12-F5 | minor | `rust/ckc/tests/ui_commit.rs:42` | Merge the duplicated command runner, copy_tree and inventory in a test-support module. | 315243e0d |
| r12-F6 | major | `rust/ckc/tests/ui_socket.rs:934` | The test started a stalled request but never established its termination. | 315243e0d |
| r12-F7 | minor | `tests/ui/red/http-ledger-500/stdout-assertions.tsv:2` | Seven red fixture sidecars are never interpreted as assertions. | 315243e0d |
| r12-F8 | minor | `rust/ckc/tests/dist_cases.rs:1381` | The restricted-label case accepts a wrong held-back document count. | fb3395ca9 |
| r12-F9 | minor | `rust/ckc/tests/release_parts.rs:390` | The writer refusal for a symlink replacing the entire guidelines parts directory checks stdout and a file, but never the exit code. | fb3395ca9 |
| r12-F10 | major | `rust/ckc/tests/recipes.rs:2870` | ci_starts_every_part reports success even when the workflow skips the step that runs the Rust gate and proof jobs. | 1bb53c6e8 |
| r12-F11 | minor | `rust/ckc/tests/recipes.rs:2382` | Both timing tests accept nonnumeric seconds in every local step’s output and ledger. | 1bb53c6e8 |
| r12-F12 | minor | `rust/ckc/tests/compendium.rs:461` | A probe emitting URL and verdict only, dropping the other four evidence fields from every row, passes the complete probe/apply test. | fb3395ca9 |
| r12-F13 | minor | `rust/ckc/tests/copy_registry.rs:150` | A valid copy_table! row with a trailing line comment is silently omitted from the table census, letting an additional unused row through all four tests. | 315243e0d |
| r12-F14 | major | `rust/ckc/tests/ui_lock.rs:79` | Writer::exited waits for exit before draining piped output. | 315243e0d |
| r12-F15 | minor | `tests/ur-ui/support.rs:271` | Remove the unreachable fallback to doc.canonical and unnecessary clone; | 315243e0d |
| r12-F16 | minor | `rust/ckc/tests/site_acceptance.rs:429` | site_acceptance claims RSM P3, but neither of the two order tests ever exercises the contract’s dangling-link vs page-invariant conflict. | 315243e0d |
| r13-F1 | minor | `README.md:47` | The only plain command given for measuring the formal specification fails from the documented repository root. | fd33a1cf4 |
| r13-F2 | minor | `docs/REFERENCE.md:104` | There are two vendored trees, not three. The compiler closure description left a retired tree in its count. | fd33a1cf4 |
| r13-F3 | major | `guidelines/cdc-2022-opioid/README.md:82` | The stated categories sum to 492 (12+67+127+176+110), not the 494 ACE documents. | fd33a1cf4 |
| r13-F4 | minor | `docs/m7-gap-taxonomy.md:49` | The current strength status understates preference clauses (31 in 15 documents) and qualifier coverage (70 rows, 225 documents using guideline_qualifier/4 including conditions, 182 with it in heads; | fd33a1cf4 |
| r13-F5 | major | `.agent/deferred.md:11` | This misquotes the distribution prerequisite and an obsolete count. | fd33a1cf4 |
| r13-F6 | minor | `docs/REFERENCE.md:124` | The export battery permits differences beyond a diagnostic prefix. | fd33a1cf4 |
| r13-F7 | minor | `docs/REFERENCE.md:1665` | There are 21 semantic predicates, not 20. | fd33a1cf4 |
| r13-F8 | minor | `docs/REFERENCE.md:1731` | The query pipeline writes scratch files as it derives each query. | fd33a1cf4 |
| r13-F9 | major | `docs/REFERENCE.md:1934` | A direct positive left recursion triggers `recursion refused` but need not fail model admission. | fd33a1cf4 |
| r13-F10 | minor | `docs/REFERENCE.md:2137` | No ledger ships for an as-yet unreviewed guideline. | fd33a1cf4 |
| r13-F11 | major | `docs/REFERENCE.md:2169` | A reviewed candidate is required before announcement. | fd33a1cf4 |
| r13-F12 | major | `docs/REFERENCE.md:2287` | On a clean automatic merge Git commits before steps 4–5. | fd33a1cf4 |
| r13-F13 | major | `.agent/archive/sko-census/scan.py:6` | The advertised scratch twin silently skips unquoted producer IDs. | fd33a1cf4 |
| r13-F14 | minor | `.claude/rules/lexicon.md:10` | The lexicon-stage pointer leads to process handling, not overlay or qcompile. | fd33a1cf4 |
| r13-F15 | minor | `.agent/archive/migrations/revise.py:11` | The live schema-revision procedure still directs maintainers to use SWI-Prolog 10.0.2. | fd33a1cf4 |
| r13-F16 | minor | `docs/REFERENCE.md:2085` | The acquisition instructions accept a leading dash and names longer than 250 bytes. | fd33a1cf4 |
| r13-F17 | minor | `vendor/ape/README.md:9` | The upstream commit is not present in the project history. | fd33a1cf4 |
| r13-F18 | major | `docs/REFERENCE.md:639` | Aggregate replay never establishes row-by-row provenance. | fd33a1cf4 |
| r13-F19 | minor | `docs/REFERENCE.md:178` | The copy check is a theorem about the copy registry, not every emitted string. | fd33a1cf4 |
| r13-F20 | major | `docs/REFERENCE.md:84` | The ledger is always read from the working tree, including after manual changes and even when it is absent there. | fd33a1cf4 |
| r13-F21 | minor | `NOTICE:9` | The blanket statement about every first-party file conflicts with the express exception for first-party work inside vendor/. | fd33a1cf4 |
| r13-F22 | major | `docs/REFERENCE.md:838` | The header is not the fixed bytes required by the parser. | fd33a1cf4 |
| r13-F23 | minor | `docs/REFERENCE.md:1493` | A superseded passage row changes no logical statement, but the table digest in every compiled document and linked question changes. | fd33a1cf4 |
| r13-F24 | minor | `docs/REFERENCE.md:2144` | For rejected or contested committed decisions, the live archive checks are intentionally skipped and the gate can succeed. | fd33a1cf4 |
| r13-F25 | major | `docs/REFERENCE.md:2158` | The public release-line runbook omits the authorized correction of public wording and correction of published loading instructions. | fd33a1cf4 |
| r13-F26 | minor | `.agent/spec.md:45` | Two theorem names in the binding decision resolve nowhere. | fd33a1cf4 |
| r13-F27 | minor | `.agent/deferred.md:20` | The image deferral’s premise that every request loads the whole composition no longer applies. | fd33a1cf4 |
| r13-F28 | minor | `.claude/rules/spec-lint.md:12` | The template checker and Rust checker do not both require a top-level non-task row: spec-lint passes a final unbulleted line that only contains .agent/deferred.md (or a malformed bracketed task); | fd33a1cf4 |
| r13-F29 | major | `docs/REFERENCE.md:2017` | The completion rule omits the governed restates status and puts individual uncovered reasons in the README rather than coverage.tsv. | fd33a1cf4 |
| r13-F30 | minor | `docs/REFERENCE.md:1969` | The pasted prompt sends the operator to the wrong compendium section for the terminal clause. | fd33a1cf4 |
| r13-F31 | major | `docs/REFERENCE.md:2292` | The conflict rule calls queries/ a compiled product. | fd33a1cf4 |
| r13-F32 | major | `docs/REFERENCE.md:2123` | The build omits a restricted guideline’s payload and labels, but publishes its ID, rights statement, URL, date and note in NOTICE and README-dist.md, not just a count. | fd33a1cf4 |
| r13-F33 | minor | `docs/REFERENCE.md:550` | The witness facts are not the whole positive body: the compiler removes comparison and arithmetic built-ins as well as NAF. | fd33a1cf4 |
| r14-F1 | minor | `.claude/rules/toolchain.md:29` | The SWI bump locator is one version behind. | fd33a1cf4 |
| r14-F2 | minor | `.claude/rules/toolchain.md:35` | The repo promises a [doc] attribute for each public recipe, but 15 of 42 use comments. | fd33a1cf4 |
| r14-F3 | major | `justfile:707` | Two of the six scan recipes have no red control. | 1bb53c6e8 |
| r14-F4 | major | `rust/ckc/src/check/agent_law.rs:60` | An ignored path can be live. Appending !/CLAUDE.local.md overrides the earlier line: git check-ignore returns 1, but the law checker still reports ok and reaches the downstream shard sentinel. | fb3395ca9 |
| r14-F5 | major | `rust/ckc/src/check/agent_law.rs:103` | Four-space list indentation with unquoted globs and an unterminated flow sequence each reach agent-law ok. | fb3395ca9 |
| r14-F6 | minor | `rust/ckc/src/check/agent_law.rs:65` | A second import inside prose (“See @README.md”) reaches agent-law ok. | fb3395ca9 |
| r14-F7 | minor | `rust/ckc/src/check/agent_law.rs:73` | A deferred row with only spaces after Accept: reaches agent-law ok. | fb3395ca9 |
| r14-F8 | minor | `rust/ckc/src/check/agent_law.rs:111` | A banned filler word in the public just help is not checked. | fb3395ca9 |
| r14-F9 | minor | `.claude/rules/spec-lint.md:12` | Both checkers are said to require a top-level non-task row as the last Tasks line. | fd33a1cf4 |
| r14-F10 | minor | `justfile:728` | ShellCheck omits two live Bash scripts, even outside archived material. | 1bb53c6e8 |
| r14-F11 | minor | `tests/id2-unit/inventory.rs:302` | The eight ignored tests match the manual classes today (three ID2, five CIX3), but no gate limits ignored tests to those classes. | e035df334 |
| r14-F12 | minor | `.claude/rules/lexicon.md:10` | The rule sends stage edits to check/process.rs. | fd33a1cf4 |
| r14-F13 | minor | `.claude/rules/lexicon.md:12` | No named plant exercises a pn_sg WordForm case mismatch. | fd33a1cf4 |
| r14-F14 | major | `rust/ckc/tests/bench_grade.rs:553` | The byte freeze has no deciding gate. The committed record test compares a regenerated report and filenames. | ea94255bc |
| r14-F15 | minor | `.claude/rules/bench.md:13` | The cold wrapper reports completion (rc 0) even on a refused load: read the call row to see child exit 1. | fd33a1cf4 |
| r14-F16 | minor | `.claude/rules/bench.md:16` | The claim that each measured part changed includes the launch function. | fd33a1cf4 |
| r14-F17 | major | `rust/ckc/tests/recipes.rs:2728` | No independent gate check fixes the required Rust step sequence or the grading verifier invocation. | 1bb53c6e8 |
| r14-F18 | minor | `rust/ckc-spec/src/ui.rs:2920` | copy_table! generates only spec functions yet its definition and invocation have no verus_keep_ghost_body guard. | fd33a1cf4 |
| r14-F19 | minor | `.claude/rules/rust.md:26` | “Shortest list alone” omits the open-key list. | fd33a1cf4 |
| r14-F20 | minor | `.claude/rules/toolchain.md:28` | The rule says wildcards are denied without exception. | fd33a1cf4 |
| r14-F21 | minor | `rust/ckc/tests/bench_gen.rs:1` | The opening contract omits the override that selects the ckc program. | ea94255bc |
| r14-F22 | minor | `.claude/rules/harness.md:30` | The clone grep includes ui_socket, but its clone is of a private fixture it just initialized. | fd33a1cf4 |
| r14-F23 | minor | `.claude/rules/harness.md:39` | Only c1_surface has a shared clone pool. sup1_surface caches the compiler, but its one HEAD clone is local to a single test and not a Weak/Arc resource. | fd33a1cf4 |
| r14-F24 | minor | `.claude/rules/harness.md:42` | Only two of five k5-sound generators assert the copy-table size. | fd33a1cf4 |
| r14-F25 | major | `justfile:688` | A test binary may start, return success and print no libtest summary. | 1bb53c6e8 |
| r14-F26 | major | `rust/ckc/src/check/front.rs:291` | The memo omits PATH although it is forwarded to SWIPL. | fb3395ca9 |
| r14-F27 | minor | `rust/ckc/src/check/pipeline_release.rs:348` | The archive README and manifest tell consumers to run SWI-Prolog without the two initialization-file suppression flags. | d1ab27d25 |
| r14-F28 | minor | `.claude/rules/ops.md:7` | The claimed text-only reader list misses two integration tests: tf_harness checks the area list in harness.md, and compendium independently replays committed .agent/compendium.md. | fd33a1cf4 |
| r14-F29 | minor | `docs/REFERENCE.md:2158` | The public release procedure says only four commit categories are allowed. | fd33a1cf4 |
| r14-F30 | minor | `.claude/rules/ops.md:16` | “One file a guideline” omits the restricted profile: a held-back guideline has no per-guideline release manifest. | fd33a1cf4 |
| r14-F31 | minor | `.claude/rules/ops.md:14` | The timing triple mixes results from different implementations. | fd33a1cf4 |
| r14-F32 | minor | `.claude/rules/ops.md:15` | The wall subtracts one task’s recorded runnable wait, not every process delay. | fd33a1cf4 |
| r15-F1 | minor | `.claude/rules/corpus.md:33` | The rule says “condition verbs are ones no rule derives” and names yields. | fd33a1cf4 |
| r15-F2 | major | `rust/ckc/src/check/cycle.rs:96` | The time-condition check sees only top-level positive guideline_unit goals. | fb3395ca9 |
| r15-F3 | major | `.claude/rules/corpus.md:40` | No corpus form check enforces the decision to write a denial as it is false that … should, not should not. | fd33a1cf4 |
| r15-F4 | minor | `.claude/rules/corpus.md:38` | Two authoring rules name census data as the disposition record; | fd33a1cf4 |
| r15-F5 | minor | `.agent/archive/migrations/check-mutant-repin.py:28` | A failure line printed by check_mutants with actual rc 2 rather than 1 is silently skipped and the re-pin command returns success. | fb3395ca9 |
| r15-F6 | minor | `.claude/rules/compiler.md:9` | The rule gives error(vocabulary(Why), context(…read_vocabulary/2…)) for unloadable tables. | fd33a1cf4 |
| r15-F7 | minor | `.claude/rules/compiler.md:12` | The rule describes event-referent erasure as a current user of cond_occurrences; | fd33a1cf4 |
| r15-F8 | minor | `.claude/rules/queries.md:16` | No committed check found for the required whitespace query vs empty document distinction. | fd33a1cf4 |
| r15-F9 | minor | `.claude/rules/compiler.md:12` | No committed check found for the pre-numbered variable guard. | fd33a1cf4 |
| r15-F10 | minor | `rust/ckc/src/check/red.rs:16` | The one-line, space-separated .argv form is not checked. | fb3395ca9 |
| r15-F11 | minor | `.claude/rules/ui.md:22` | The dense t0.., hue modulo 12, hover and click claim omits the fixed limit at index 48. | fd33a1cf4 |
| r15-F12 | minor | `.claude/rules/ui.md:20` | The bundle text points to verb_forms for owned words. | fd33a1cf4 |
| r15-F13 | minor | `.claude/rules/queries.md:18` | The rule equates trace rc 2 with a single answers_file(...) diagnostic. | fd33a1cf4 |
| r15-F14 | minor | `rust/ckc-spec/src/ui.rs:440` | The approved missing-README fixture and title() intentionally show g.gid as the heading if no title is available. | fd33a1cf4 |
| r15-F15 | minor | `.claude/rules/ui.md:23` | The rule says any regular form of a judgment row matching the scope words suppresses the scope explanatory sentence. | fd33a1cf4 |
| r15-F16 | major | `rust/ckc/tests/ui_contrast.rs:85` | The contrast census only notices # hex tokens. | 315243e0d |
| r15-F17 | minor | `.claude/rules/ui.md:20` | The bundle rule says vbd-repin.py follows LDG in UR P7. | fd33a1cf4 |
| r15-F18 | minor | `.claude/rules/ui.md:23` | The fixture named after the retired temporal.tsv diagnostic contains a malformed vocabulary.tsv and pins “kind at row 2”. | fd33a1cf4 |

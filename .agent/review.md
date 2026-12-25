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
| B-0 | the full gate on the target commit: every step green (`ops.md` CI gate: a run on that commit = its gate record) | open | |
| B-1 | `ckc ui serve` in a scratch clone: sign-in from the printed address, index, guideline, document, records pages, one decision posted from a real browser → its ledger row, a stale form refused, each page kind screenshotted at desktop + phone width + inspected, stop → the port refuses | open | |
| B-2 | `ckc ui render <out>` twice: rc 0, one page per route, byte-identical | open | |
| B-3 | `ckc ui check` rc 0 + `just mobile` | open | |
| B-4 | `ckc ui request GET` guideline + document → the rendered page's bytes; a wrong path, a wrong method + a `POST` without its token → their documented answers | open | |
| B-5 | `ckc compile <id>` (scratch clone): rc 0, `guidelines/` byte-identical | open | |
| B-6 | `ckc queries <id>` (scratch clone): rc 0, byte-identical | open | |
| B-7 | `ckc check` rc 0 + every meter; `just guideline <id>`, `just combination <id>`, `just ci-shards` | open | |
| B-8 | `ckc align <id> <docid>` over a committed document's own rows: rc 0, its committed file | open | |
| B-9 | `ckc review-manifest <id>`: rc 0, digests = what the pages show + the ledger holds | open | |
| B-10 | `ckc release-manifest` + `just amend-manifest` on the clean commit: no change | open | |
| B-11 | `ckc dist build <dest>` twice + `just release-kb <identifier> <dest>`: rc 0, byte-identical bags, contents + sidecar per REFERENCE | open | |
| B-12 | `ckc certify <id>` + `ckc certify --cases`: rc 0 | open | |
| B-13 | `ckc v1 model <manifest> [<question>]` + `ckc v1 model-check`: the empty smoke, CDC + a patient, a question, a wrong list, an inadmissible manifest → each outcome's rc, stdout, stderr per contract `wfc` D9 | open | |
| B-14 | `ckc obligations` + `ckc v1 combination-check` over CDC + a planted second guideline: `ok`, `found`, `refused` lines | open | |
| B-15 | `ckc v1` `check`, `aggregate-check`, `recursion-check`, `answer`, `trace`, `trace-check` over CDC's committed files: rc + bytes = the committed ones | open | |
| B-16 | `ckc compendium merge`, `probe`, `apply` over planted inputs in a scratch copy: rc, tables, refusals | open | |
| B-17 | `ckc bench gen`, `run`, `cold`, `grade` over a small instance; `tools/sb-run-manifest-rerun`; `tools/sb-series` up to its guards (a series itself needs the user's ruling on its machine) | open | |
| B-18 | `just tools` + `just swipl` on an installed toolchain: rc 0, nothing reinstalled; both on an empty toolchain | open | |
| B-19 | `just outdated`: rc 0, `held` rows alone | open | |
| B-20 | `just kani`, `just kani-advisories`, `just image-scan`: rc 0 | open | |
| B-21 | `just fuzz` (weekly length): rc 0, every reader ran | open | |
| B-22 | `just late-mutants`: rc 0, each row at its pinned first violation | open | |
| B-23 | `just mutants` on one credited target: runs, output written, rc per cargo-mutants | open | |
| B-24 | `just bump-tool`, `bump-kani`, `bump-verus`, `bump-crate` at the pinned versions (scratch clone): lock files byte-identical | open | |
| B-25 | `just ledger`, `ledger-classify`, `ledger-import` over a scratch ledger: rows, verdicts, a second import adds nothing | open | |
| B-26 | `ckc` surface: no argument, `--help`, an unknown subcommand, each subcommand's usage error → usage text + rc | open | |
| B-27 | REFERENCE § Releasing dry run in a scratch clone (throwaway key) + the merge rehearsal `.agent/archive/rehearsals/release-merge.py` | open | |
| B-28 | README + REFERENCE as an outsider: every command a reader is told to run, in a fresh clone | open | |
| B-29 | REFERENCE § Loading a whole knowledge base in plain SWI-Prolog over a built archive: every listing runs + answers as stated | open | |
| B-30 | `just ci <unit>` on the closing commit, clean tree: green | open | |

### Lens × module

| id | lens | module | verdict | evidence |
|---|---|---|---|---|
| C-sem | correctness | sem (two readers) | open | |
| K-sem | cleanup | sem (two readers) | open | |
| A-sem | altitude | sem (two readers) | open | |
| S-sem | claim soundness | sem (two readers) | open | |
| V-sem | verification integrity | sem (two readers) | open | |
| C-cust | correctness | cust (two readers) | open | |
| K-cust | cleanup | cust (two readers) | open | |
| A-cust | altitude | cust (two readers) | open | |
| S-cust | claim soundness | cust (two readers) | open | |
| V-cust | verification integrity | cust (two readers) | open | |
| C-emit | correctness | emit (two readers) | open | |
| K-emit | cleanup | emit (two readers) | open | |
| A-emit | altitude | emit (two readers) | open | |
| S-emit | claim soundness | emit (two readers) | open | |
| V-emit | verification integrity | emit (two readers) | open | |
| C-check | correctness | check | open | |
| K-check | cleanup | check | open | |
| A-check | altitude | check | open | |
| S-check | claim soundness | check | open | |
| V-check | verification integrity | check | open | |
| C-cli | correctness | cli | open | |
| K-cli | cleanup | cli | open | |
| A-cli | altitude | cli | open | |
| S-cli | claim soundness | cli | open | |
| V-cli | verification integrity | cli | open | |
| C-bench | correctness | bench | open | |
| K-bench | cleanup | bench | open | |
| A-bench | altitude | bench | open | |
| S-bench | claim soundness | bench | open | |
| V-bench | verification integrity | bench | open | |
| C-ui | correctness | ui | open | |
| K-ui | cleanup | ui | open | |
| A-ui | altitude | ui | open | |
| S-ui | claim soundness | ui | open | |
| V-ui | verification integrity | ui | open | |
| C-recipes | correctness | recipes | open | |
| K-recipes | cleanup | recipes | open | |
| A-recipes | altitude | recipes | open | |
| S-recipes | claim soundness | recipes | open | |
| V-recipes | verification integrity | recipes | open | |
| C-harness | correctness | harness | open | |
| K-harness | cleanup | harness | open | |
| A-harness | altitude | harness | open | |
| S-harness | claim soundness | harness | open | |
| V-harness | verification integrity | harness | open | |
| C-tests-a | correctness | tests-a | open | |
| K-tests-a | cleanup | tests-a | open | |
| V-tests-a | verification integrity | tests-a | open | |
| C-tests-b | correctness | tests-b | open | |
| K-tests-b | cleanup | tests-b | open | |
| V-tests-b | verification integrity | tests-b | open | |
| C-tests-c | correctness | tests-c | open | |
| K-tests-c | cleanup | tests-c | open | |
| V-tests-c | verification integrity | tests-c | open | |
| S-docs | claim soundness | docs | open | |
| K-docs | cleanup | docs | open | |
| S-agent | claim soundness | agent | open | |
| K-agent | cleanup | agent | open | |
| V-corpus | verification integrity | corpus | open | |

### Spec fit

| id | clause | verdict | evidence |
|---|---|---|---|
| F-I1 | `Intent` goal 1: an executable KB that software can query + combine; conditions, timing, severity, strength, preference kept | open | |
| F-I2 | `Intent` goal 2: clinician-auditable compilation; the coverage plan tracks each gap class; the review is as easy as possible | open | |
| F-I3 | `Intent` goal 3: verified-kernel pattern; small human-read spec, pinned checker, escape audit, custody chain, translation validation, SWI-Prolog an untrusted producer | open | |
| F-I4 | `Intent` scope: fetch, normalize, compile, review locally, export deterministically; no serving layer, no language model at run time; human-read = ACE + spec + named Prolog closure | open | |
| F-D1 | `Decisions` 1: Product = KB artifacts | open | |
| F-D2 | `Decisions` 2: Language boundary: Prolog owns ACE→knowledge emission | open | |
| F-D3 | `Decisions` 3: Consumption→Rust affirmed: no mature Prolog verifier → that role… | open | |
| F-D4 | `Decisions` 4: Verification line | open | |
| F-D5 | `Decisions` 5: Search order | open | |
| F-D6 | `Decisions` 6: Patient answers | open | |
| F-D7 | `Decisions` 7: Scale target | open | |
| F-D8 | `Decisions` 8: IMP accepted risks | open | |
| F-D9 | `Decisions` 9: Review custody | open | |
| F-D10 | `Decisions` 10: Spine: M5 closed | open | |
| F-D11 | `Decisions` 11: Schema evolution | open | |
| F-D12 | `Decisions` 12: Strength class | open | |
| F-D13 | `Decisions` 13: Authoring principle | open | |
| F-D14 | `Decisions` 14: Numeric threshold | open | |
| F-D15 | `Decisions` 15: Prohibitions | open | |
| F-D16 | `Decisions` 16: Condition scope | open | |
| F-D17 | `Decisions` 17: Deontic conditions | open | |
| F-D18 | `Decisions` 18: Judgment words | open | |
| F-D19 | `Decisions` 19: Dose arithmetic | open | |
| F-D20 | `Decisions` 20: Witness selection | open | |
| F-D21 | `Decisions` 21: Review UI | open | |
| F-D22 | `Decisions` 22: Publication scope | open | |
| F-D23 | `Decisions` 23: Supersession | open | |
| F-D24 | `Decisions` 24: Corpus: knowledge-only fixture-free ACE compiled under the schema | open | |
| F-D25 | `Decisions` 25: Deps minimal + enumerated | open | |
| F-D26 | `Decisions` 26: Announcement | open | |
| F-D27 | `Decisions` 27: Review: check set fixed before reading; every row adjudicated | open | |

### Conformance

A row = a bullet or paragraph of the file's body, counted from its top.

| id | clause | verdict | evidence |
|---|---|---|---|
| L-claude-5 | Install/configure project-local; work within the launch dir + children; every file there… | open | |
| L-claude-9 | Git: pushes = yours, directly (solo work from one machine; the remote moves only by a… | open | |
| L-claude-10 | Gate command = the full check chain `.claude/rules/` records, with the fast gate beside… | open | |
| L-claude-14 | UI, UI copy, charts + figures, 2D/3D animation → read `.agent/law/design.md` first. | open | |
| L-claude-15 | Task close → remove the temporary + stale artifacts + dangling symlinks it left in… | open | |
| L-claude-16 | AI agents = the sole developers → agent-optimized = the default for every text outside… | open | |
| L-claude-17 | State rules, facts + warnings plainly, without provenance (dates, discovery events,… | open | |
| L-claude-18 | Prompts + instruction files state task, finish line + constraints; thinking depth = the… | open | |
| L-claude-19 | Instruction files = yours to maintain → update any the moment it's improvable; a flaw in… | open | |
| L-claude-20 | `.claude/rules/` reaches MAIN + every teammate with no brief line (one started before a… | open | |
| L-claude-21 | `@path` imports (instruction files) + attaches (my messages) a file CC leaves unloaded;… | open | |
| L-claude-22 | Human-facing = surfaces a person reads at consumption time: messages to me, shipped… | open | |
| L-claude-23 | Elegant, tightly-scoped modular components; deduplicate; KISS + UNIX where apt; refactor… | open | |
| L-claude-24 | Comments = the `why` fresh agents would otherwise re-derive every pass: the constraint,… | open | |
| L-claude-25 | Target sufficient scope, evidence-backed claims + real success criteria. Established… | open | |
| L-claude-27 | Units = the shortest path to the consumable artifact, and that alone. Off-path… | open | |
| L-claude-28 | Checks, tests, `Verification integrity`, `Assurance tier` + review law bind shipped code… | open | |
| L-claude-37 | `.agent/spec.md` = the sole attached state, imported at the top of this file → MAIN +… | open | |
| L-claude-39 | Routed state: `Phase` line 1 = `<PHASE> — <scope>`; below it my request verbatim, `>` on… | open | |
| L-claude-40 | This file, `.agent/law/`, `.claude/agents/` + `.agent/spec-lint` = copies of a shared… | open | |
| L-claude-41 | Rules upkeep rides the `Tasks` clearing: each phase close + each MAINTAIN request close… | open | |
| L-bench-1 | Frozen bytes: `bench/sb/annex/` + `bench/sb/semantics.md` (the run manifest + the… | open | |
| L-bench-2 | `ckc bench run <root> <instance dir> <calls> <work dir>` = the library path a program… | open | |
| L-bench-3 | `ckc bench grade <runs> [<attempt>]` = the verdict + the report from the logs alone… | open | |
| L-bench-4 | Series = `tools/sb-series run <root> <new runs dir>` from a clean tree + its release… | open | |
| L-bench-5 | Record = `bench/sb/acceptance/runs/` + `report.md`. It stands for the tree as long as the… | open | |
| L-bench-6 | Firing: `rust/ckc/tests/bench_grade.rs` (every rule of D4 planted alone over a synthetic… | open | |
| L-bench-7 | Closed campaigns of the retired certificate design: `.agent/archive/sb1-pool/` (plans,… | open | |
| L-clinician-design-P1 | This project's human surfaces = clinician-facing in a conservative clinical setting →… | open | |
| L-compiler-1 | One schema on main, identifier 2 (contracts `.agent/archive/contracts/c1.md` + `id2`; the… | open | |
| L-compiler-2 | Schema revision migration (declaration indicators added) =… | open | |
| L-compiler-3 | Writer: a document clause line (rule or fact) spells each variable that occurs once in it… | open | |
| L-compiler-4 | Editing gotchas: read DRS fields via `arg/3` + `==` (unification silently instantiates… | open | |
| L-compiler-5 | Modes = compile, proof, question; the composition modes (check, aggregate-check,… | open | |
| L-compiler-6 | Bounded replay (per-doc P7 in the fork; aggregate P9 in the kernel with the same bounds):… | open | |
| L-compiler-8 | Root exact groups (contract `.agent/archive/contracts/root-exact.md`): APE wraps an… | open | |
| L-compiler-9 | tests/red: every probe pins class + rc + byte-exact stderr through its required `.expect`… | open | |
| L-corpus-P1 | Protocol = docs/REFERENCE.md § Operating; supported ACE constructs = the `ace_to_pl.pl`… | open | |
| L-corpus-9 | Inexpressible protocol: a normative statement the controlled language cannot express →… | open | |
| L-corpus-10 | Typing = spec Decisions `Authoring principle`: a meaning some schema carrier holds is… | open | |
| L-corpus-11 | Align authoring (`ckc align <gid> <docid>` stdin rows… | open | |
| L-corpus-12 | Vocabulary table (`guidelines/<id>/vocabulary.tsv`; grammar = `docs/REFERENCE.md` §… | open | |
| L-corpus-13 | Dose arithmetic (contracts `.agent/archive/contracts/da2.md`, `da3.md`; REFERENCE §… | open | |
| L-corpus-14 | Hedges (contract `.agent/archive/contracts/s2.md` D10; shapes = REFERENCE § Strength… | open | |
| L-corpus-15 | Scope exclusions (contract cs1; REFERENCE § Scope exclusions; the guideline's table holds… | open | |
| L-corpus-16 | Absence conditions (user ruling, CS2b; per-sentence table… | open | |
| L-corpus-17 | Superseded statements (spec Decisions `Supersession`; contract… | open | |
| L-corpus-18 | Judgment words (user ruling; contract `.agent/archive/contracts/jdg.md`; REFERENCE §… | open | |
| L-corpus-19 | Duties that share a referent the source names once (`collaborate on a plan and share… | open | |
| L-corpus-20 | Prohibitions = SHOULD over a negation (spec Decisions `Prohibitions`): `If … then it is… | open | |
| L-corpus-21 | Generic claims about a role quantify: `Every clinician can often misunderstand …`, never… | open | |
| L-corpus-22 | A source example (`e.g.`) → an inert example fact (`A medication-combination-example… | open | |
| L-corpus-23 | Derived referents: every indefinite of a rule or universal consequent outside a box… | open | |
| L-corpus-24 | A `vocabulary.tsv` byte change re-pins two fixture families anchored on the CDC table:… | open | |
| L-corpus-25 | A change of `pl/cdc2022-opioid-rec02.pl`'s line count or `audit/derived-entities.tsv`'s… | open | |
| L-corpus-26 | A committed question's ACE edit re-projects its `queries/pl/<qid>.pl` (variables… | open | |
| L-corpus-27 | `rights.tsv`: header `profile	statement	url	retrieved	note`; profiles… | open | |
| L-corpus-28 | Committed corpus + query artifacts change only through `ckc compile` / `ckc queries` from… | open | |
| L-harness-1 | Suite = `rust/ckc/tests/<suite>.rs` (`just test` runs all, one = `cargo test --test… | open | |
| L-harness-2 | Suites by area (the fast gate's choice, `ops.md`): | open | |
| L-harness-3 | Unit tests of `ckc` stand in its library: `cargo test -p ckc --lib`. | open | |
| L-harness-4 | A suite that `grep -rl target/release/ckc rust/ckc/tests tests --include=*.rs` lists (or… | open | |
| L-harness-5 | `check_mutants` = `ckc check` plants whose first violation precedes the SWI-Prolog stage… | open | |
| L-harness-6 | `v1_suite` cases materialize at their recording layout… | open | |
| L-harness-7 | Frozen historical bytes stay frozen: a live expectation built on them passes one adapter… | open | |
| L-harness-8 | The fenced blocks of REFERENCE § Loading a whole knowledge base run as published:… | open | |
| L-harness-9 | `#[ignore]`d = the manual tier (`ops.md` Step ledger): `id2_unit` P5–P7 (user ruling),… | open | |
| L-harness-10 | Regeneration: `tests/certify-one/` = `.agent/archive/generators/certify-one-fixtures… | open | |
| L-harness-11 | A suite that swaps a guideline's table derives its review manifest again before it asks… | open | |
| L-harness-12 | A fixture input ends in `.in`: a tracked `.pl` outside the Prolog inventory reds `ckc… | open | |
| L-harness-13 | `c1_surface` + `sup1_surface` share a compiler stage + HEAD clones per process (a `Weak`… | open | |
| L-harness-14 | Mutation credit (`.agent/law/late.md` `Engineering`) = `just mutants '<cargo target… | open | |
| L-harness-15 | Properties (contract `tf`) run through `check(cases, strategy, test)` of… | open | |
| L-harness-16 | Generators + port records: `.agent/archive/generators/` (`replay [rev]` →… | open | |
| L-lexicon-1 | Clex = `vendor/clex/clex_lexicon.pl` (97,527 facts, verbatim upstream pin 20960a5c;… | open | |
| L-lexicon-2 | Clex is authoritative for the words it provides: a ulex entry duplicating one… | open | |
| L-lexicon-3 | Ulex `pn_sg/3` WordForm is case-sensitive to the ACE surface. | open | |
| L-lexicon-4 | Any `lexicon.ulex` byte change rewrites the ulex digest in every `guideline_document/4`… | open | |
| L-ops-1 | Toolchain (dev machines): a system swipl ≠ 11.0.4 → `just swipl` (idempotent,… | open | |
| L-ops-2 | Rust tooling = `just tools` (sha256-pinned installs into `.toolchain/`; `rust/verus.lock`… | open | |
| L-ops-3 | Deterministic SWI: always `-f none -F none`; writer options explicit. | open | |
| L-ops-4 | Standing decisive chain = `just gate` (root `justfile`; `.toolchain/bin` on PATH) = `just… | open | |
| L-ops-5 | Full gate per unit (`.agent/law/late.md` `Gate`) = `just ci <unit>` (CI gate bullet),… | open | |
| L-ops-6 | Fast gate (iteration; latency-bounded) = the steps + tests the change reaches,… | open | |
| L-ops-7 | Parts of the corpus chain (contract `inc`): `just guideline <id>` = `ckc check guideline… | open | |
| L-ops-8 | Memo (`CKC_MEMO=<absolute dir>`; absent or empty = every run starts): stores the stdout… | open | |
| L-ops-9 | `ckc check` stops at its first violation: repository laws, each guideline's vocabulary… | open | |
| L-ops-10 | Commit order: stage before the decisive check (`git ls-files` reads the index: a green… | open | |
| L-ops-11 | CI gate (`.agent/law/late.md` `Gate`) = `just ci <unit>` (unit names: main = the unit id… | open | |
| L-ops-12 | Step ledger (`.agent/law/late.md` `Gate`) = `<git-common-dir>/ckc-gate-ledger.tsv`… | open | |
| L-ops-13 | Release lines (procedure = `docs/REFERENCE.md` § Releasing; rulings = spec Decisions… | open | |
| L-ops-14 | Corpus loop (ruling on `CLAUDE.md` `Session flow` MAINTAIN bodies + `Routing`) = the… | open | |
| L-ops-15 | Unit contracts (IMPLEMENT + MAINTAIN): `.agent/contracts/<unit>.md` = testable predicates… | open | |
| L-ops-16 | Authority map: simplified overview → root `README.md`; pipeline + audit story →… | open | |
| L-ops-17 | Scratch/probe work → gitignored `.scratch/`; standalone git ops there set… | open | |
| L-ops-19 | Notation (ruling on `CLAUDE.md` `Authoring` one-token symbols): instruction text uses `→`… | open | |
| L-ops-20 | Presentation rule (user): durable files read as this project's own findings — reference… | open | |
| L-queries-P1 | Law = the K2/K3 spec (`rust/ckc-spec/src/{engine,answers,trace}.rs`); its four… | open | |
| L-queries-1 | One schema (c1; identifier 2 on main, contract id2): every question record =… | open | |
| L-queries-2 | Question mode: query sentence law = two-level — post-parse count in a query-only… | open | |
| L-queries-3 | Answer (`ckc v1 answer <answer-manifest.tsv> <query-pl>`; rc0 = 2 stdout lines, rc1 =… | open | |
| L-queries-4 | Trace (`ckc v1 trace <answer-manifest.tsv> <query-pl> <answers-pl>`; rc0 = trace artifact… | open | |
| L-queries-5 | `tests/queries/` + `guidelines/*/queries/` bytes = committed pins; `ckc check` re-derives… | open | |
| L-queries-6 | Empty-stderr assertions need a UTF-8 locale (LC_ALL=C adds SWI source-load warnings with… | open | |
| L-rust-1 | Direct rust Bash calls (outside `just`, which exports them itself):… | open | |
| L-rust-2 | `just rust` = `fmt-check` → `clippy` → `verify` → `build` → `trust` → `test` → `deny` →… | open | |
| L-rust-3 | Workspace: `ckc-spec` (trusted, MAIN-authored, human-read) + `ckc-kernel` (implementation… | open | |
| L-rust-4 | `verify` = the canary → `cargo clean` of both crates (cargo can keep an unchanged crate's… | open | |
| L-rust-5 | Solver law: a timeout or rlimit change = a proof change, never a retry or a bigger… | open | |
| L-rust-6 | Format = `verusfmt --edition 2024` (`just fmt` writes, `fmt-check` grades; rustfmt… | open | |
| L-rust-7 | Lint = `cargo clippy --workspace --all-targets -- -D warnings`. Kernel-wide allows live… | open | |
| L-rust-8 | `ckc trust-audit rust` (`just trust`): escape tokens in workspace members, comments… | open | |
| L-rust-9 | Kernel unit flow (MAIN implements): `wt/<unit>` (ruling on `CLAUDE.md` `Execution` Git:… | open | |
| L-rust-10 | Bindings: a spec fn that the shell composes through `contract.rs` is constructive… | open | |
| L-rust-11 | Proof lessons: | open | |
| L-rust-12 | Clause index (contract `cix3`): `k2_index` gives the engine's `call` its candidates… | open | |
| L-spec-lint-P1 | Repository law = `ckc check` agent-law (`check/agent_law.rs`; firing = the `agent-law-*`… | open | |
| L-toolchain-1 | Install = `just tools`: every sha256-pinned tool into `.toolchain/` (idempotent;… | open | |
| L-toolchain-2 | CI = `.github/workflows/ci.yml` on pushes to `main` + `ci/` (`just ci`, `ops.md`) + PRs… | open | |
| L-toolchain-3 | Verifier canary = the first step of `just verify`; `just canary [verus]` grades a… | open | |
| L-toolchain-4 | Kani = `just kani` (secondary gate, weekly): `rust/kani/bootstrap.sh` (offline install… | open | |
| L-toolchain-5 | Fuzz = `just fuzz [<seconds>] [<target>…]` (secondary gate, weekly; contract `fz`):… | open | |
| L-toolchain-6 | Dependency policy = `rust/deny.toml` (advisories; licenses `Apache-2.0 ¦ Apache-2.0 WITH… | open | |
| L-toolchain-7 | Bumps, one recipe per pin kind (its comment lists the rows it derives): crate = `just… | open | |
| L-toolchain-8 | Recipe law; check = `rust/ckc/tests/recipes.rs` (each recipe through the real `just` over… | open | |
| L-toolchain-9 | Scans, each with a red input that must fail in every run: secrets = gitleaks over the… | open | |
| L-ui-P1 | Live law = docs/REFERENCE.md § Reviewer interface + `.claude/rules/clinician-design.md` +… | open | |
| L-ui-1 | `ckc ui serve¦render¦check¦request¦copy-check` (`rust/ckc/src/ui/`): std `TcpListener` on… | open | |
| L-ui-2 | Committed-corpus law: the reviewer surface reads HEAD, never the working tree… | open | |
| L-ui-3 | Session (contract `.agent/archive/contracts/sec7.md`, user ruling R1 of… | open | |
| L-ui-4 | Rendered commit (review custody): document pages carry hidden `commit` = the snapshot… | open | |
| L-ui-5 | Ledger write (contract `.agent/archive/contracts/pdl.md`): a POST whose path names a… | open | |
| L-ui-6 | Bundle v3 (contract vbd; user ruling: a decision covers the passage, its coverage row,… | open | |
| L-ui-7 | Copy law: every fixed string the interface can emit lives in the kernel copy registry… | open | |
| L-ui-8 | Highlight: artifact `guidelines/<gid>/align/<docid>.tsv` rows `group	side(src¦ace)	start… | open | |
| L-ui-9 | Word meanings + reading words (contract `.agent/archive/contracts/ur.md`; Decisions… | open | |
| L-ui-10 | Contrast law (`.agent/law/design.md` quality floor; `clinician-design.md` high-contrast… | open | |
| L-ui-11 | Superseded statements (contract `.agent/archive/contracts/sup4.md`; Decisions… | open | |
| L-ui-12 | Phone layout (n22): page head = charset meta → `<meta name="viewport"… | open | |
| L-ui-13 | Separators (n23, user ruling replacing the generated ` · ` / ` — ` defaults): copy entry… | open | |
| L-ui-14 | Fixture harness = `rust/ckc/tests/ui_fixtures.rs` over `tests/ui/{red,green}/` (86 red +… | open | |
| L-ui-15 | AM6 hazard: regenerating goldens from the current binary rewrites case-authored pins to… | open | |
| L-vendor-1 | Fork edits: a modified upstream file needs a prominent in-file notice — GPL-3.0 §5(a) via… | open | |

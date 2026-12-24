---
paths:
  - "rust/ckc/tests/**"
  - "rust/ckc-kernel/src/*_tests.rs"
  - "rust/ckc-kernel/src/wf_seam.rs"
  - "tests/**"
  - ".agent/archive/generators/**"
  - ".agent/archive/migrations/**"
---

# Test harness law

- Suite = `rust/ckc/tests/<suite>.rs` (`just test` runs all, one = `cargo test --test <suite>` with `rust.md`'s exports). Its first comment = the contract, what it grades, its variables → read that comment first; `tf_harness` refuses a suite without one or without its area below (each plant runs every time). Variables: `CKC_<…>_BIN` = a prebuilt `ckc`, `CKC_<…>_{COMPILER,PRODUCER,MIGRATION,JUSTFILE}` = a mutant of that file (red replay).
- Suites by area (the fast gate's choice, `ops.md`):
  - engine, codec, traces (kernel `k1`–`k3`, `compare`, `arith`): `v1_suite`, `cli`, `q18_fixed_name_census`, `cix_cli`, `eso_acceptance`, `cs0_acceptance`, `da1_acceptance`, `nt1_acceptance`, `k3_naf_probe`, `kca_acceptance`; kernel tests `cix_tests`, `cix3_tests`, `kca_tests`
  - emission (fork + kernel `m6`): `s1_compiler`, `s2_compiler`, `nt1_surface`, `da2_acceptance`, `root_exact`, `bf_emission`, `dc_contract`, `imp_acceptance_dc`, `ws_unit`, `ws_controls`, `imp_acceptance_ws`, `pos_property`, `compiler_guards`, `sgw_acceptance`; kernel test `m6_order_tests`
  - certification (kernel `m6`, `m7`): `certify_one`, `c1_codec`, `s1_codec`, `s2_codec`, `cs1_acceptance`, `sup1_acceptance`, `dc_contract`, `rev_k` (variant ordinals)
  - vocabulary table: `c1_surface`, `q13_temporal_properties`, `cs1_surface`, `sup1_surface`
  - verified statements (kernel `wf_*`, `model_cli.rs`, `model_producer.pl`): `wf_unit`, `wf_gate`, `wf_cli`, `imp_acceptance_model`, `imp_acceptance_ta` (the gate), `sb_oracle`, `kcm_acceptance` (the opening's order); kernel tests `kcm_tests`, `wf_seam` (`cargo test -p ckc-kernel wf_seam`: ~8 min unoptimized)
  - whole corpus: `imp_characterization`, `consumer_recipe`, `bf_consumers`, `sgw_acceptance`, `check_mutants`, `wf_unit` `p4_cdc`
  - several guidelines together (`check/combination.rs`, `ckc obligations`; contract `cmb`): `combination` (its cases = `tests/combination/<case>/`, a new union failure = one more case + its `union.expect`)
  - schema identifier: `id2_unit`, `imp_acceptance_id2`, `kani_constants`
  - alignment: `align_suite`, `align_probes`, `aln_acceptance`
  - reviewer UI (`ui.md`): `ui_fixtures`, `ui_socket`, `ui_lock`, `ui_commit`, `pdl_acceptance`, `ui_contrast`, `ur_ui`, `sup4_ui`, `rd_disclosure`, `rev_k`, `n22_viewport`, `n23_separators`, `copy_registry`, `site_acceptance` (several guidelines: isolation, order of faults, failed render; contract `rsm`); kernel test `rsm_tests` (prepared pages against a reference from `ui.rs`)
  - release: `dist_cases` (the bag), `release_parts` (the tracked manifest's files, the archive's memory; contract `rsp`), kernel test `rsp_tests`; scale benchmark (`bench.md`): `bench_fixtures`, `bench_gen`, `bench_run`, `bench_grade`
  - repository + gate: `trust_battery`, `check_mutants`, `compendium` (`ckc compendium …`), `recipes` (`toolchain.md`), `memo` (the run memo + the parts of `ckc check`), `tf_harness`
  - byte-level readers (request, form, ledger, table, codec, manifest + log parsers): `readers` = every entry of `ckc::fuzz::READERS` (`rust/ckc/src/fuzz.rs`) over its committed inputs + 4,000 edits of them; a new reader of outside bytes = one more entry + target + seed (contract `fz`)
- Unit tests of `ckc` stand in its library: `cargo test -p ckc --lib`.
- A suite that `grep -rl target/release/ckc rust/ckc/tests tests --include=*.rs` lists (or whose support module it lists) runs the release binary, not the build under test → `just build` first, else it grades the old program. One that `grep -rlE '"clone"|clone_head'` lists clones HEAD → commit first; the clone comes from `support/head.rs` `clone_head`: one guideline (`cdc-2022-opioid`) however many the repository holds → a commit above HEAD where another one had to go (contract `sto`).
- `check_mutants` = `ckc check` plants whose first violation precedes the SWI-Prolog stage (a row's `.expect` = that violation); the later ones = `just late-mutants` (one full `ckc check` a row); `recorded_commits_are_read_once` counts the git processes of a 500-row ledger over 50 commits. Position + digest re-pins after a corpus or table change = `corpus.md`'s scripts.
- `v1_suite` cases materialize at their recording layout (`.scratch/m5u2/suite/cases/<case>/` inside a private root), because pinned reject bytes embed those paths; `[profile.dev.package.ckc-kernel] opt-level = 3` keeps its limit cases near release speed.
- Frozen historical bytes stay frozen: a live expectation built on them passes one adapter per later generation — `tests/bf/reorder.rs` (body order), `tests/singletons/anonymize.rs` (`_` spelling), `tests/id2-live/adapter.rs` (schema identifier, a pinned site count), `tests/frozen-pages/*.rs` (pages, `ui.md`) → the next generation = one more adapter + its replay old corpus → committed corpus, never rewritten bytes.
- The fenced blocks of REFERENCE § Loading a whole knowledge base run as published: `consumer_recipe`, `tests/id2-unit/recipe.rs` + `imp_acceptance_model` (every block), `bench_fixtures`, the frozen bench oracle `bench/generate/run_manifest/oracle.rs` (declaration, tables + check alone) → an edit there reaches all five. Its control (plain search never finishes) = 20 s or a resource error, whichever the host reaches first (user ruling).
- `#[ignore]`d = the manual tier (`ops.md` Step ledger): `id2_unit` P5–P7 (user ruling), the `cix3_tests` scaling probes.
- Regeneration: `tests/certify-one/` = `.agent/archive/generators/certify-one-fixtures <repo-root>`; red + green probe pins = `compiler.md`; UI goldens + pins = `ui.md`; `tests/eso` = contract `eso` § Acceptance fixture regeneration. A regeneration from the binary under test pins its defects too → read the churn against the contract before it counts.
- A fixture input ends in `.in`: a tracked `.pl` outside the Prolog inventory reds `ckc check`.
- `c1_surface` + `sup1_surface` share a compiler stage + HEAD clones per process (a `Weak` registry, the last `Arc` removes them, a dead pid's leftovers go at creation); `run_wide_*_leave_nothing` = the leak check.
- Mutation credit (`.agent/law/late.md` `Engineering`) = `just mutants '<cargo target selection> [-- <test-binary args>]' <rust/-relative files>…`: cargo-mutants, default operators, in place inside a disposable worktree of HEAD (suites read fixtures outside `rust/`) → `rust/target/mutants/<HEAD>/mutants.out/{caught,missed,timeout,unviable}.txt`; rc 2 = missed mutants, each in the crediting commit body with its ruling. `verus!` bodies yield no mutants → the run credits a test's shell files, the proofs its kernel + spec callees.
- Properties (contract `tf`) run through `check(cases, strategy, test)` of `rust/ckc/tests/support/prop.rs` = proptest under the committed seed + a count-bounded shrink, no persistence, fork or time budget; `config` spells every field, because proptest's defaults + macro read `PROPTEST_*` → no suite builds a runner or config of its own (`tf_harness` scans for it). A shrunk counterexample → a named example test.
- Generators + port records: `.agent/archive/generators/` (`replay [rev]` → `identical|differs` per kernel file; the k5-sound ones assert the copy-table size; spec-only macros gate on `verus_keep_ghost_body`, the registry's `use super::{data_*,shape_*}` on `verus_keep_ghost`), `.agent/archive/migrations/` (`u4-*` carry no extension).

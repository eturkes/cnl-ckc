---
paths:
  - "rust/ckc/src/bench/**"
  - "rust/ckc/src/model_cli.rs"
  - "rust/ckc/tests/bench_*.rs"
  - "tools/sb-*"
  - "bench/sb/**"
---

# Scale benchmark law (contracts `.agent/archive/contracts/sb.md` = families, annex, generator, oracles; `sb2.md` = harness, grade, acceptance)

- Frozen bytes: `bench/sb/annex/**` + `bench/sb/semantics.md` (the run manifest + the fixtures' tests hold their digests), the ×100 instances outside the tree (contract `sb` D2) + every committed run. The annex's tables name their contract by its path of that day, `.agent/contracts/sb.md`. The run manifest's `union` rows = the pinned answers; its `setting` + `source` rows describe the tree that made it (a rerun, `tools/sb-run-manifest-rerun <repo>`, writes the present one's).
- `ckc bench run <root> <instance dir> <calls> <work dir>` = the library path a program embeds (`contract::wf_load` with the static gate + the embedded producer in `serve` mode, launched by the command's own function `model_cli.rs` `producer`), one log line a step; it knows no expected answer. `ckc bench cold … <kind> …` = one `ckc v1 model` process. Both start in the repository root; exit 0 complete | 2 its own trouble | 3 the producer's | 4 a refused load.
- `ckc bench grade <runs> [<attempt>]` = the verdict + the report from the logs alone (rules = contract `sb2` D4: a failure of the system outranks every defect of the evidence; one replacement for a void run, any miss stands). Plan = `bench/sb/acceptance/series.tsv`, pins = `pins.tsv` + the `union` rows; an answer without a pin rests on the kernel's verdict.
- Series = `tools/sb-series run <root> <new runs dir>` from a clean tree + its release build (~3 h) on the machine the user rules (spec Decisions `Scale target`): one system unit a run on CPUs 2 3 6 7, 32 GiB, no swap, every other top-level slice + scope on 0 1 4 5 for the unit's life (its own start + stop commands, so a lost caller leaves no shield up; `shield` | `unshield <dir>` by hand), `SB_PAUSE` = user units stopped for its length, sleep inhibited. Tell the host's other sessions first; afterwards `systemctl show -p AllowedCPUs` of the top-level slices reads as before. `<runs>/cpus-before` names other slices → never committed.
- Record = `bench/sb/acceptance/runs/` + `report.md`. It stands for the tree as long as the library, the gate, the producer's program + its launch function are the measured ones (contract `sb2` P7: `rust/ckc-kernel/src/wf*.rs`, `rust/ckc-spec/src/{wfm,model}.rs`, `rust/ckc/prolog/model_producer.pl`, `LIMITS` + `producer` in `model_cli.rs`): a change there → a new series, or the report says which commit it measured.
- Firing: `rust/ckc/tests/bench_grade.rs` (every rule of D4 planted alone over a synthetic run of the committed plan, both limits' own values, the bound of R, every pinned answer compared, the committed record regraded byte for byte; `CKC_BENCH_GRADE_TEST_BIN`), `bench_run.rs` (a 16-document knowledge base in SWI-Prolog 10.0.2: the log's order, each answer = the command's bytes, a refused base, five failing producers + two wrong lists, the cold run; `CKC_BENCH_RUN_TEST_BIN`), `bench_gen.rs` + `bench_fixtures.rs` (generator, fixtures).
- Closed campaigns of the retired certificate design: `.agent/archive/sb1-pool/` (plans, receipts, decision record), `.agent/archive/sb1-t460p/`; the ×100 checkpoint before the acceptance + the excluded patient's oracle: `.agent/archive/sb2/`.

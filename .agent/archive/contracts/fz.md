# fz — coverage-guided fuzz targets for the untrusted + byte-level readers (contract)

Row: `.agent/deferred.md` "Test form, the fuzz half" (the harness half = contract `tf`).

## Tier

`shell` (test infrastructure; no spec, no kernel). A reader fault that a campaign finds = its own fix here when it sits in the shell; one in the kernel or the spec → its own row.

## Design

- D1 `rust/ckc` becomes a library + a program: `src/lib.rs` = today's `main.rs` (`pub fn main`), `src/main.rs` calls it. No behavior changes.
- D2 `src/fuzz.rs`: `READERS` = the table `(name, fn(&[u8]) -> bool)`, one entry a reader, over the bytes the reader gets from a socket or a file; the answer = whether the input passed the readers of the entry (`bench_tables`: one of its formats, each held by a committed input in its own unit test; `bench_log`: the end of the run was read), + the suite wants one committed input that does (a fixture that a reader refuses, or a path that a law passes over, leaves an entry green + deaf; a law that reports nothing has read nothing). An entry panics where the reader panics, or where a law that costs one line fails. Path-taking readers split into a pure reader + its file access.
  - `request` = the HTTP request parser of `ui serve` (`serve.rs` `parse`, generic over the stream); `form` = a decision form's body through the posted commit + the post outcome over a one-document guideline
  - `coverage` | `manifest` | `ledger` = the site's + `ckc check`'s table readers; `vocabulary` = the vocabulary + supersession tables
  - `prolog` = the K1 codec (`v1_check`; `v1_read` of an accepted text accepts again); `composition` = the composition manifest; `answers` = a question's answers file with its traces over one small fixed composition (an engine's model list has no reader: the kernel compares bytes)
  - `bench_log` | `bench_tables` = the readers of `bench/{grade,plan,generate}.rs`
- D3 `rust/ckc-fuzz/` (own `[workspace]`, own lock, outside `just rust`, as the Kani harness): `fuzz_targets/<name>.rs` = one `cargo-fuzz` target a reader; `corpus/<name>/` = its committed seeds + every input that ever crashed it. `cargo-fuzz` = a row of `rust/tools.lock`; its crates (libfuzzer-sys + build closure) come from crates.io by the lock's checksums, outside `rust/vendor`, because no gate step + no product builds them.
- D4 Toolchain: the pinned stable rustc with `--sanitizer none`. The row asked for a pinned nightly: a nightly is needed for `-Zsanitizer` alone, + the readers are safe Rust (`ckc trust-audit`), so an address sanitizer has nothing to find in them; coverage instrumentation = stable codegen flags. Debug assertions + overflow checks stay on.
- D5 `just fuzz [<seconds>] [<target>…]` (default 300 s a target, one process a CPU): builds, then runs the planted target first (the `request` reader with a panic behind two accepted conditions; it must be found inside the box, else rc 2), then every campaign from the committed seeds with a per-input limit of 10 s + 2 GB; the control runs on every CPU (one run found it 7 times in 10 within 100 s). A crash, a hang or an exhausted memory = rc 1 + the input printed in base64 with the target's name. Weekly ci.yml job `fuzz`.
- D6 Suite `rust/ckc/tests/readers.rs` (every `just test`): the three name sets agree (table, targets, seed directories, each with >= 1 seed); every committed input replays; the property harness's `check` drives each entry over edits of its seeds (byte writes, cuts, repeats, tokens spliced from another seed).

## Predicates

- P1 `just test` replays every committed input + the edits, inside 60 s here; a panic planted in one reader reds it with the reader's name.
- P2 `just fuzz` finds the planted panic inside its box; without the plant's seed path (a target that never reaches it) the recipe reports the miss, rc 2.
- P3 Campaigns: >= 1 h of one CPU a target on nixbox at the close; each finding fixed or ruled, its input committed.
- P4 `ckc`'s commands answer as before (the suites); the product archive's bytes unchanged.
- P5 `just tools`, `just outdated`, `just bump-tool` cover the new pin; `just outdated` reads the fuzz lock; the weekly job runs green on a probe branch.

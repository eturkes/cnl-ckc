# UP3 — every dependency + toolchain pin at its latest release (contract)

Request (user, MAINTAIN): upgrade every dependency + toolchain pin to its latest release; current vs latest per entry; each major bump → its changelog's breaking changes against our call sites; full gate with scanners + each runnable `Artifacts` entry driven; a held pin → `.agent/deferred.md` row naming the blocker.

## Census (base d088b8ce7)

`just outdated`: rc 1, `67 pins, 25 drift, 3 held, 0 errors`; the rows below it = MAIN's reads of the pins that recipe leaves out.

| pin | current | latest | status |
|---|---|---|---|
| Verus | release/0.2026.12.20.7c69201 | same | ok |
| rustc (follows Verus) | 1.100.1 | 1.101.0 (2026-12-22) | held: Verus row |
| Z3 (bundled by Verus) | 4.16.0 | z3-5.5.0 | held: Verus row |
| syn, synstructure, convert_case | 2.0.119, 0.13.2, 0.4.0 | 3.0.10, 0.14.0, 0.12.0 | held: Verus row |
| Kani / CBMC | 0.69.0 / 6.11.0 | same | ok |
| Kissat (bundled) + installer crates nix, windows-link, windows-sys | 4.0.1; 0.31.4, 0.2.1, 0.61.2 | 4.0.5; 0.32.0, 0.101.0, 0.101.0 | held: Kani row |
| SWI-Prolog source + CI image | 10.0.2 | 11.0.4 (major) | UP3b |
| rustup-init | 1.29.2 | 1.29.4 | UP3a |
| just | 1.59.0 | 1.60.0 | UP3a |
| verusfmt | 0.7.4 | 0.7.5 | UP3a |
| cargo-deny | 0.20.2 | 0.22.3 (0.x: two breaking steps) | UP3a |
| zizmor | 1.31.1 | 1.33.1 | UP3a |
| node | 26.12.1 | 26.15.1 | UP3a |
| chrome-headless-shell | 156.0.8078.47 | 159.0.8154.112 (three majors) | UP3a |
| shellcheck | 0.11.0 | 0.12.0 | UP3a |
| trivy | 0.76.1 | 0.77.0 | UP3a |
| gitleaks, cargo-mutants, cargo-fuzz | 8.30.1, 27.1.0, 0.13.2 | same | ok |
| autocfg, block-buffer, cpufeatures, crc32fast, flate2, getrandom, hashbrown, hybrid-array, indexmap, libc, rand, regex-syntax, sha2 | 1.5.1, 0.12.1, 0.3.1, 1.5.3, 1.1.10, 0.4.3, 0.17.1, 0.4.15, 2.14.2, 0.2.191, 0.10.3, 0.8.11, 0.11.1 | 1.5.2, 0.12.3, 0.3.2, 1.5.6, 1.1.11, 0.4.4, 0.17.2, 0.4.16, 2.15.0, 0.2.192, 0.10.5, 0.8.12, 0.11.3 | UP3a |
| cc (fuzz workspace; released during the upgrade) | 1.15.0 | 1.16.0 | own commit |
| r-efi (through getrandom) | 6.0.0 | 7.2.0 (major) | UP3a |
| eslint; its locked packages | 10.13.0; 77 | 10.17.0; newest each requirement admits | UP3a; the rest held: ESLint row |
| eslint-plugin-no-unsanitized | 4.1.5 | same | ok |
| actions checkout, cache, upload-artifact, download-artifact | v7.0.1, v6.1.0, v7.0.2, v8.0.2 | same | ok |
| runner | ubuntu-26.04 | newest Ubuntu image | ok |
| APE / Clex fork base | 5f4d5354 / 20960a5c | upstream HEAD same | ok |
| Python (`.python-version`) | 3.15 | 3.15 (3.15.3; interpreter here 3.15.2) | local refresh |

## Tier

data: each surface is graded again by the gate for free (emitted bytes by the byte-stable recompile + `ckc certify`, the kernel literal by Verus, the driver by every red + green probe, the recipes by `recipes.rs` + ShellCheck). UP3b changes a kernel literal + the release record → one closing-diff `reviewer`, every lens.

## Predicates

UP3a tools, crates, ESLint
- P1 each UP3a row's lock names the latest release; `cargo update --dry-run` in the three workspaces = 0 packages.
- P2 breaking entries against call sites: cargo-deny 0.21 + 0.22 (`unmaintained` default → `workspace`: `rust/deny.toml` sets it; new diagnostics concern ignores + build-script allows, absent here), r-efi 7 (UEFI targets alone, never compiled here), ShellCheck SC2337 (a `grep -q` that ends a pipe under pipefail: `bump-kani`'s empty-field guard → a checked assignment), Chrome 157–159 + node 26.13–26.15 → `just mobile` with its red inputs.
- P3 npm packages younger than a day (minimatch, @isaacs/nonrecursive-glob-match, ajv): publisher = the maintainer's trusted workflow with provenance; code read for process, network + eval use.

UP3b SWI-Prolog 11.0.4
- P1 pins: `just swipl` = the 11.0.4 archive (sha256 = swi-prolog.org's published one), CI container = Docker Hub's 11.0.4 digest, identity guard = exactly 11.0.4, release record `meta swipl 11.0.4` in spec, kernel + manifest.
- P2 every MODIFIED | COMPAT entry V10.0.2..V11.0.4 (core + the packages loaded here) ruled against the call sites.
- P3 byte stability: compile + queries leave `guidelines/` unchanged; every expected byte of the suites unchanged except version pins, each exception ruled here: `consumer_recipe` `a_negation_waits_for_the_table_it_reads` + `wf_cli` `call_loop_once_and_serve` expect SWI-Prolog's error where they expected its wrong list (upstream ebcaef9c1, in 11.0.2: a cut over an incomplete table is an error; the published recipe + the producer never cut there). A zero code keeps its canonical spelling `\u0000` in every writer (compiler, DRS driver, producer), whatever SWI-Prolog's own writer prints.
- P4 the image scan's ignore list = the new image's fixed HIGH + CRITICAL CVEs alone.
- P5 the row "SWI-Prolog hang at halt" is ruled by its acceptance check (10,000 reader runs at this pin): 0 hangs → the row left the queue.
- P6 text naming the runtime's version or behavior (README, REFERENCE, rules, spec) states 11.0.4's.

## Gate identity

Each unit: `just ci <unit>` green on its commit; closing commit: `just outdated` = the held rows alone, the weekly jobs (`advisories`, `kani`, `fuzz`, `updates`) by `workflow_dispatch`, each runnable `Artifacts` entry driven by its command.

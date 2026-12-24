# sto — repository storage at scale: a measured plan, one-guideline test clones (contract)

Row: `.agent/deferred.md` "Repository storage at scale" (scale review item 24; findings S24–S26, S32, S34, S48 of `.agent/archive/scale-review/release.md`).

Premise checked first: the review multiplied working-tree bytes (9.6 GB of compiled Prolog at ×1,000). Git stores the compressed form: this repository's 1,061 commits, about 30 of them whole-corpus re-derivations, hold CDC's compiled Prolog in 4.2 MB of pack (224 MB raw) + its source PDFs in 1.0 MB. So the question = which limit breaks first, at how many guidelines.

## Tier

`shell` (tests + a rehearsal script) + a plan document. No product code, no spec, no kernel.

## Deliverables

- D1 `.agent/storage-plan.md` = the plan: per limit of GitHub (repository, push, object, matrix, runner disk, release asset; each with its verbatim source line) the size today, the measured size at ×1,000, the number of guidelines that reaches it, the remedy + its trigger. Every size carries its command.
- D2 `.agent/archive/rehearsals/storage-scale.py` plants the storage of N guidelines: the repository's own history + N - 1 permuted copies of the CDC guideline at each named revision, in a bare repository. A permutation keeps a file's repeats + frequencies, so a copy compresses like the original, and leaves nothing for git to share between copies = an upper bound.
- D3 `rust/ckc/tests/support/head.rs` `clone_head`: the one HEAD clone of the suites, whose corpus = one guideline (`cdc-2022-opioid`). A repository of one guideline → the clone stands on HEAD itself; else on a commit above HEAD without the other guidelines' directories + manifest files, its `shared.tsv` written again by the program under test. Users: `c1_surface`, `check_mutants`, `cs1_surface`, `dist_cases`, `nt1_surface`, `s1_compiler`, `s2_compiler`, `sup1_surface`. What spans guidelines stays the `combination` part's.

## Predicates

- P1 The planted ×1,000 repository (two whole-corpus revisions): pack size after `git repack -adf`; bytes of the second revision's thin pack; a depth-1 clone's pack; a blob-less sparse clone with one guideline: `.git` + tree. Repository <= 10 GB, push <= 2 GB, the sparse job's disk <= 1 GB.
- P2 `just guideline <id>` over a sparse checkout that lacks every other guideline = the full checkout's lines, rc 0.
- P3 Per run: a repository of two guidelines → `clone_head` leaves `guidelines/` = {the subject, `schema.pl`}, `release-manifest/guidelines/` = {the subject}, a clean status, and `ckc check` reaches the SWI-Prolog stage there. With the bounding taken out the test fails.
- P4 The eight suites pass unchanged on this repository + in a repository of three guidelines (`corpus-scale.py … 3`); disk of their clones there = the one-guideline size.
- P5 `just rust`'s `test` time: no more than today's.

## Out of scope

An archive a guideline (the user's row "Per-guideline release readiness"); sources or compiled products outside git (the plan states when, no limit asks for it below ×1,000); CI checkouts that change nothing at one guideline (the plan carries the tested recipe + its trigger).

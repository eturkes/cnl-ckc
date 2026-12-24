# Repository storage at scale

Sizes as the number of guidelines (N) grows, the limit each one meets, the remedy + its trigger. Plain git holds everything up to the first trigger; nothing leaves git below ×1,000.

Measured on one CDC-sized guideline (13.2 MB of tracked files, 1,524 files) + on a planted repository of 1,000: this repository's whole history, then 999 copies of the guideline at two revisions between which 529 of its 1,523 files change (cd8639707^, cd8639707). Each copy is a letter permutation of its own → it compresses like the guideline + shares nothing with another copy = an upper bound. Rerun = `python3 -I .agent/archive/rehearsals/storage-scale.py <repo-root> <dest.git> 1000 'cd8639707^' cd8639707` (~9 min, 3 GB), then the commands named below in `<dest.git>`.

## Sizes

| What | One guideline | ×1,000 | Command |
|---|---|---|---|
| working-tree bytes | 13.2 MB (compiled Prolog 9.6 MB) | 13.3 GB, 1,534,778 files | `git ls-tree -r -l HEAD` |
| packed, one revision | 1.91 MB (compiled Prolog 0.45 MB; the source PDF leads) | 2.1 GB | `git clone --depth 1 --no-checkout` |
| packed, two revisions | — | 2.93 GiB | `git repack -adf`, `git count-objects -vH` |
| packed, the CDC guideline's whole history (1,061 commits, ~30 of them whole-corpus re-derivations) | 6.5 MB (compiled Prolog 4.3 MB for 224 MB raw) | 6.5 GB by proportion | `git rev-list --objects HEAD -- guidelines \| git pack-objects` |
| push of one whole-corpus revision | 0.2 MB (best deltas) – 0.5 MB | 0.91 GB | `git pack-objects --revs --thin --stdout` |
| one guideline's checkout: depth 1, no blobs, sparse | — | 119 MB of files + 229 MB of `.git` (the index of all entries leads), 6 s | recipe below |

## Limits

GitHub's words: repository, push, object, directory = docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits; recommendation = …/working-with-files/managing-large-files/about-large-files-on-github; release = …/releasing-projects-on-github/about-releases; matrix + concurrency = docs.github.com/en/actions/reference/limits; runner = …/actions/reference/runners/github-hosted-runners.

| Order | Limit | Reached at N | Remedy |
|---|---|---|---|
| 1 | "Total concurrent jobs" on the Free plan = 20 (one corpus job a guideline, 377–1,111 s) | ~100: a full run waits > 1 h | jobs only for changed guidelines + `combination` on a `ci/<unit>` push, every guideline weekly = a ruling on what the per-commit gate means → the user's; else a higher plan |
| 2 | "A job matrix can generate a maximum of 256 jobs per workflow run" | 255 (`just ci-shards`: one job a guideline + `combination`) | `ci-shards` groups ids: `ceil(N / 200)` guidelines a job, each still its own `just guideline <id>` |
| 3 | "We recommend repositories remain small, ideally less than 1 GB, and less than 5 GB is strongly recommended" | ~500 for 1 GB; ~770 for 5 GB with CDC's history each | none needed for function; fewer whole-corpus re-derivations (the schema freezes at the first publication) |
| 4 | runner disk "14 GB" (public Linux runner) | ~700 (checkout 13.3 MB + history ~3 MB a guideline, beside ~2 GB of tools) | the sparse checkout below |
| 5 | release asset "must be under 2 GiB" | ~1,100 (1.93 MB a guideline) | an archive a guideline (`.agent/deferred.md` "Per-guideline release readiness") |
| 6 | "On-disk size: 10 GB" | ~1,500 with CDC's history each | compiled products leave git: a release asset + a digest row a guideline; the ACE + the source stay |
| 7 | "Push size: This limit is enforced at 2 GB." | ~2,200 for one whole-corpus revision (~950 for a first import) | push in batches: a commit a group of guidelines |
| 8 | "Directory width (number of entries in a single directory): 3,000" | 3,000 (`guidelines/`) | a level by issuer |
| – | object "enforced at 100 MB" | never by N: the release manifest is one file a guideline; the largest object = 3.4 MB (Clex) | – |

Solved: the eight suites that clone HEAD keep one guideline in the clone (`rust/ckc/tests/support/head.rs`); a whole clone each would take 8 × 13 MB × N + fill a runner at ~50 guidelines.

## Sparse checkout of one guideline (tested; for limits 2 + 4)

```sh
git clone --filter=blob:none --no-checkout <url> repo && cd repo
git sparse-checkout set --no-cone '/*' '!/guidelines/*/' '/guidelines/<id>/'
git checkout
```

- `just guideline <id>` (check, compile, queries, certify) is green there. `just combination` needs every guideline: it refuses + names what is absent.
- The review ledger's recorded commits are read through `git archive`: without their blobs git fetches one at a time → fetch them in one batch first: `git rev-list --objects --missing=print <recorded commit>… -- guidelines/<id> | sed -n 's/^?//p' | git fetch origin --no-tags --no-write-fetch-head --filter=blob:none --stdin`. The whole history (`--depth` absent) stays: `ckc check` reads the log.
- In `.github/workflows/ci.yml` = the `corpus` job's checkout step (`filter`, `sparse-checkout`, `sparse-checkout-cone-mode: false`) from the shard's ids, `combination` whole.

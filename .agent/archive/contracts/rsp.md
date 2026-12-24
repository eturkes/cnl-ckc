# rsp — release manifest cut by guideline, archive streamed (contract)

Row: `.agent/deferred.md` "Release streaming + partitions" (scale review items 20, 23). Builds on contracts `m5u4` (P5 manifest), `m5u6` (bag), `n4` (`amend-manifest`).

Defects: `release_rows::sorted` inserts into a vector (Θ(A²) shifts over A members), `partition` looks each member's profile up from the first guideline on (Θ(A·G)); `derive` holds `git archive`'s whole tar, then every member's bytes, `dist_archive::build` the whole gzip, `extract` the whole tar; `release-manifest.tsv` = one tracked file (234,657 B for one guideline → GitHub's 100 MiB blob limit at ~447).

## Tier

`kernel` (`release_rows.rs`, `release_impl.rs`: exec alone, same `ensures`) + `shell` (`check/{pipeline_release,dist,dist_archive,dist_check,dist_probes}.rs`, `justfile` `amend-manifest`). No `ckc-spec` byte, no `contract.rs` signature, no corpus byte: the archive of an unchanged corpus keeps its bytes.

## Design

- D1 Sort. `sorted` = a top-down merge sort over positions, then one clone a member. `sort_members` puts an earlier member BEHIND a later one with the same path → on a tie the merge takes the right half's member first. Proof: `merge` as a spec fn, `insert_member(x, merge(p, q)) == merge(insert_member(x, p), q)` (order transitive + total, no sortedness needed), hence `sort_members(a + b) == merge(sort_members(a), sort_members(b))`.
- D2 Partition. `partition` keeps the last guideline's id, profile + url: one lookup a run of members of one guideline (the staged list is in path order; any order stays correct).
- D3 Tracked manifest = the whole manifest (`contract::release_manifest`, unchanged, still the bag's `release-manifest.tsv`) cut by guideline: `release-manifest/guidelines/<gid>.tsv` = the `member` + `source` rows under `data/guidelines/<gid>/` + the `label` rows of that guideline's documents, `release-manifest/shared.tsv` = every other row (`meta`, the tag files, `data/guidelines/schema.pl`), each in the whole's order. A guideline without a row (rights `restricted`) has no file. Each row stands in exactly one file. The root file `release-manifest.tsv` goes.
- D4 One law over that set, three views; every refusal rc 1, the writer + `ckc check` on stdout (`ckc: dist: release manifest …`), the build on stderr (`dist: manifest-drift …`):
  - `ckc release-manifest` makes the working files equal to the set: writes a missing or differing file alone, removes the part of a guideline that left (named `guidelines/<id>.tsv`, its first row a `member` of that id). Before the first write it refuses a link at `release-manifest`, `release-manifest/guidelines` or a file of the set (`is a symlink: <path>`), something else than a file there (`is not a regular file: <path>` | `is not a directory: <path>`) + any other file under the two directories (`does not know the file: <path>`), which is its author's.
  - `ckc check` compares the working files: the same refusals + `missing: <path>` | `stale: <path>` (a part that left included), both with `; regenerate: ckc release-manifest`. Its two live builds read HEAD, so a repair counts once it is committed.
  - `ckc dist build` compares HEAD's files, modes included: `<key>` = the first differing row by kind (`member`, `source`, `label`, `meta`), then key; rows alike (a row moved, repeated or out of order, a lost line feed, a file beyond the set, a link) → the first differing file's path; no file in HEAD → `release-manifest`. Drift outranks a rejected or contested verdict.
- D5 Streaming. `git archive` writes its tar into the private stage, which goes once unpacked; members are digested one file at a time; the plan holds path, digest + size, the bytes stay in the stage. The archive goes through tar + gzip into the pending file under the destination, digest + length counted on the way. Refusal order: destination, archive path, collision, sidecar path; an error while the pending file is written now precedes a collision. `extract` reads one member at a time + drains the stream: a gzip defect outranks every tar defect. One bounded file comparison serves the collision + `ckc check`'s two live builds, which stay (they prove determinism on the real corpus) + run side by side once the check's own stage is gone.
- D6 `just amend-manifest` takes the directory: working files, index + untracked files under `release-manifest` equal HEAD first, else rc 2; the amend carries added, changed + removed parts; other staged changes stay staged.

## Predicates

- P1 Archive bytes: `ckc dist build` on this unit's tree with the base program over the base tree with the same corpus = the same sha256 (the bag's name included: the last commit touching a release input is the same).
- P2 The cut: each file of the set = the bag's rows of that guideline, in their order, by an owner table of the test's own (six guidelines: ids in prefix relation, one named like a tag file, one `shared`; all three profiles; document ids that say nothing of their guideline): `rust/ckc/tests/release_parts.rs`.
- P3 Each refusal + repair of D4 fires: the build over 11 faults, the writer over stale | missing | left | foreign | link | directory (nothing written on a refusal) in `release_parts.rs`; `ckc check` = the `release-part-*` rows of `check_mutants`; `amend-manifest` with a changed, a new + a removed part, a dirty, an untracked + a staged-only file (`recipes`, the working-file guard planted).
- P4 Time: `release_manifest` over 200,000 members in ascending, descending + interleaved order ends within a bound the base misses by far (kernel test); positions move, no vector shifts.
- P5 Memory: peak resident memory of `ckc dist build` itself (`VmHWM`, git + tar apart) over 32 MiB of incompressible members of 1 MiB <= 12 MiB above the same build over one, the second run comparing with the first's archive; base red. `extract`: a member stands on disk before the archive is read to half (unit test); a cut or changed gzip trailer outranks a broken header. Corpus: ×20 renamed copies of CDC, the program's own peak <= its ×1 peak + 2 KiB a member.
- P6 The largest part of that ×20 set = CDC's own size; `shared.tsv` has as many rows as at ×1 → 1,000 CDC-sized guidelines = 1,000 files of ~0.23 MB, none near 100 MiB.
- P7 `just verify` 0 errors; `ckc-spec` byte-identical; the Verus-issue scans; `dist_cases` + every pinned envelope green, re-pinned only where D4 names another path.
- P8 Oracle (tester): `release_manifest`, `dist_digest_lines`, `dist_tagmanifest_lines` against a reference written from `release.rs` over generated members: duplicate paths, unsorted input, 0 | 1 | many members, members of one guideline apart from each other, ids in prefix relation, all three profiles, a guideline without a profile row, one profiled twice, a member without a guideline.

## Out of scope

Per-guideline release archives + per-guideline release lines (`.agent/deferred.md` "Per-guideline release readiness" = the user's ruling); the whole manifest inside the bag (its rows stay in memory: ~1 KiB a member); a digest cache over unchanged guidelines.

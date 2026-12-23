# SB1 t460p campaign: results + checksums

Record = `bench/sb/confirmation.md` § t460p campaign. The campaign closed as HOLD before its last phase ran; its raw data is deleted (user ruling at the close), these tables stay.

| path | content |
|---|---|
| `decisions/<phase>-<class>.tsv` | `ckc bench decide` output per class; phase `e2` = the B1 slice rows + R, `d1e` = phase F (the 13 DC-shaped identities), `confirm` = phase C (the static path) |
| `grades/<phase>-<attempt>.tsv` | `ckc bench grade` output per attempt; `repair` = phase D's first run |
| `receipts/<kb_identity>.tsv` | phase A: the census receipt per knowledge identity; `<repo>` in a `command` row stands for the checkout path, every other byte as recorded |
| `direct-load/c4u-0<n>-{load-bound,loads}.tsv` | phase D's first run: the load bound + load time of 4 of its 9 identities (uncredited: the host's kernel changed before the rest ran) |
| `d1e-eval/` | phase F's evaluation: per-call rows, the reference ratios `R_iq`, verdict, witnesses, descriptive deltas, the phase split of a call |
| `noise-e2-f.tsv`, `noise-c.tsv` | host conditions per attempt (throttle counters, hottest zone, foreign CPU) |
| `evidence.tsv` | one row per deleted raw-data directory: files, bytes, `tree_sha256` = sha256 over the directory's sorted `sha256sum` lines; prefix `t460p/` = this campaign, `pool/` = the pool campaign + its builders' evidence |

Check a restored directory: `evidence-digest.sh <out.tsv> <root> <name-prefix> <depth>` writes the same row for each directory `depth` levels under `root` (depth 0 = `root` itself).

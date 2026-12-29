# cmp — compendium tooling: merge a sweep, probe access, refresh rows (contract)

Row: `.agent/deferred.md` "Compendium harvest tooling" (scale review item 25, finding P6 of `.agent/archive/scale-review/process.md`).

Defect: `.agent/compendium.{md,tsv}` (475 organizations, 1,118 rows) is written by scripts of the ignored scratch directory (`merge_rows.py`, `compendium_io.py`, `check_compendium.py`, `probe_urls.py`, `apply_probe_access.py`) that a clone lacks, that count a manifest by index although `ckc check` counts it by issuer (user ruling at REV-S), and whose runbook names a retired gate.

## Tier

`shell` (dev tooling, no product surface, no spec, no kernel): `rust/ckc/src/check/compendium/{mod,sources,merge,probe}.rs` (reader + validator = functions of the two texts).

## Design

Reading an organization's index stays a `researcher`'s work: what it finds = one report a sweep; the commands do everything after it.

- D1 Report = UTF-8 text, one record a line, cells joined by tabs, blank lines + lines from `#` skipped:
  `org` + the 7 organization cells (a row that exists) | `new-org` + 7 cells (a row that must not exist, or exists with the same bytes) | `row` + the 6 guideline cells. A swept cell of a dated sweep = `<date> <method>; <n> index entries`, with or without ` -> <e> eligible + <x> excluded`: the merge writes the counts itself.
- D2 `ckc compendium merge <report>…` over the working files:
  - an org belongs to one report; a sweep = an `org` | `new-org` record with a dated swept cell. A row's *indexes* = the names after `indexed-by=` in its notes, else its issuers; none where the notes say `off-index(`.
  - A sweep is total: every row whose indexes were all swept in this merge goes, then the reports' rows come in. Kept verbatim whatever a sweep says: `queued`, `in-progress`, `done` rows (a report's row for the same artifact is suppressed, its differing cells printed), an `off-index` row the reports do not carry.
  - Same artifact = same URL, or same issuers + title without case. Two reports that carry it must agree in every cell (one row results). A report's row that meets a kept row replaces it only with standing: a swept organization of this merge is among the kept row's issuers or indexes, or the new row names every issuer of the kept one; else refused. A report's row that meets two kept rows (one by its URL, another by its issuers + title) + equals neither is refused, both named: replacing either leaves the other to meet the same report again. Replacements print their differing cells.
  - Refused: a `row` none of whose indexes (an `off-index` row: none of whose issuers) is swept in this merge; an unknown `org`; a `new-org` whose name equals another's once case, dash forms, punctuation, a leading `the`, a trailing `foundation | inc | incorporated` + the words `of | for | the` are dropped; `CPGs=yes` with fewer than two independent sources (D5).
  - Then every dated manifest's counts are written from the merged rows (a co-issued row counts for each issuer, as `ckc check` counts), both tables are sorted, + the two texts pass `ckc check`'s own compendium validator before either file is written. A refusal prints every problem, writes nothing, rc 1. The same reports again → the same bytes.
- D3 `ckc compendium probe <evidence.tsv> [<report> | <org>…]` fetches without credentials each URL whose row is not `excluded(`: of the report, of the named organizations' rows, else of every row. One process at a time (a lock in the git directory); one request a host at a time, >= 1.5 s between two; the hosts side by side. `curl` reads the first 64 KiB. Evidence row = `url verdict http type bytes final`; verdict:
  `open` | `open(reader)` (the direct answer was refused, challenged or empty, the text proxy `r.jina.ai` returned a body of > 800 bytes without a challenge, gate or error mark) | `gated(<sign>)` | `challenge(<sign>)` | `empty(<code>)` | `http(<code>)` | `error(<curl exit>)`. A transfer that ends before its body does (and before the 64 KiB) = `error(<curl exit>)`, whatever status it began with; a host = its name without case or the scheme's own port. Transient answers (error, empty, 403, 408, 425, 429, 5xx) are asked up to three times. The bare word `captcha` marks a challenge unless a 2xx answer fills the 64 KiB (a form script's text table carries the word).
- D4 `ckc compendium apply <evidence.tsv> [<report>]` writes the evidence into the report, else into the table (= the refresh of a harvested table): `open…` → access `open`, a `provisional(access …)` status → `unqueued`; anything else → `unverified` + `provisional(access unverified: <verdict>)` for a row whose access was pending; a row that is `open` + `unqueued` already loses it to `http(404)` | `http(410)` alone, because a refusal or a failed transfer says nothing about the artifact. Left alone: `excluded(`, `blocked(`, `queued`, `in-progress`, `done`, a `paywalled(` | `login(` access (a person named the gate), a `provisional(` of another reason, a row without evidence. A `gated` verdict prints for a ruling. Over the table: sorted + validated as D2. The same evidence again → the same bytes.
- D5 Independence of enumeration sources (`compendium.md` § Protocol 1): the owner table, the frames an organization controls + the stable-identifier forms of the retired `compendium_io.py`, as data beside the rule; used by D2 + by `ckc check`, which today reads no source cell.
- D6 The gap list (669 candidates) → `.agent/archive/compendium-gaps.tsv`; `compendium.md` + `.agent/archive/harvest-technique.md` name the commands + state the issuer count once; the scratch scripts lose their mentions.

## Predicates

- P1 Suite `rust/ckc/tests/compendium.rs` over small planted tables: one case a rule of D2 + D4 (each refusal prints its problem, leaves both files' bytes, rc 1), replay = same bytes, the merged tables pass `ckc check`'s validator.
- P2 The committed table: `merge` of a report made from an organization's own committed rows changes no byte, for every swept organization together.
- P3 `probe` against a fake `curl` on `PATH` (answers by URL, a log of start + end times): each verdict of D3, the three tries, one request a host at a time with the gap, two hosts side by side.
- P4 `ckc check` refuses a `CPGs=yes` organization whose sources share one owner, or whose bibliographic source has no identifier (red pin in `check_mutants`); the committed table passes.
- P5 A live run: `probe` + `apply` over one swept federal organization's rows + one whose access stands `unverified`, on this machine; its evidence read by MAIN.
- P6 `rg -n '\.scratch' .agent/compendium.md .agent/archive/harvest-technique.md` names no tool of this unit.

## Out of scope

Reading an index, new sweeps, eligibility rulings, the gap list's adjudication (out of project scope: `compendium.md` § Protocol 3), promotion into the queue (`.agent/compendium.md` § Queue promotion).

# DCC census — rulings (contract dcc; validator `check.py`)

Population = the 927 regions of `guidelines/cdc-2022-opioid/coverage.tsv` at the census base (`wt/dc` fe710eca): 492 `ace`, 246 `restates`, 189 `uncovered`. Criterion = contract dcc D2 (meaning, never a word list); dispositions = D3; MAIN rules every candidate, a reader's class + lead = input.

## Method

- Readers: classifier-2..6 (classifier, sol), one contiguous slice each (187 / 187 / 187 / 187 / 184 rows incl. one planted row per slice); brief + per-region packs (passage, ACE, projection notes; a restates row beside its target's ACE); validator per deliverable rc 0, `unknown` 0.
- Hidden recall controls (planted, stripped from `census.tsv`): S20-91 A, S27-91 B, S33-91 A, S47-91 B, S56-91 A = 5/5 found with the planted class; the real S59-14 (B) and the seed S37-19 (B) found.
- MAIN's checks: every reader candidate re-read against its passage + ACE (table below); a fixed-seed sample of 20 `none` rows (seed 20261117) = 20/20 agree; the keyword net (177 hits: denial phrases, status markers, projection-note drops) cross-checked: its 6 denial-phrase hits = S37-19 B + 5 none (S21-14 an external report of need, S34-06 + S34-07 + S62-01 `unnecessary` = clinical judgment, S59-05 a clinical prerequisite), its 29 status-marker hits = none in census + net read alike; the new B regions carry no net phrase (found by meaning alone).
- Limits: no C control was planted ⇒ recall for a true root deontic is unmeasured (readers split on C: 0 of 374 rows in slices 1–2, 9 of 187 in slice 4); A + B recall = the planted 5/5 + S59-14 + the seed.

## User rulings (AskUserQuestion at the census; spec Decisions)

- DCC-Q1 = the ¬SHOULD surface `it is false that … should …` ("It is false that … should (Recommended)", over `should not` + `it is not recommended that`); a denied must-level requirement = `it is false that … must …` (`must not` is not ACE). Evidence: S37-19 in the three surfaces = byte-identical clauses; the `it is false that` surface certifies.
- DCC-Q2 = S24-13 is a denial ("Rewrite as a denial (Recommended)", over keeping the ban form the Prohibitions migration e9bcdb68 gave it).

## Candidates (reader lead → MAIN's ruling)

| region | reader | class | disposition | ruling |
|---|---|---|---|---|
| S37-19 | B re-author (c4) | B | re-author | seed: "tapering does not need to occur immediately" ≈ `may delay`; → `it is false that the clinician should immediately taper …` |
| S59-14 | B re-author (c6) | B | re-author | "no longer recommended" = a withdrawn recommendation holding even where the exception grants `may use` → added denial |
| S59-16 | B re-author (c6) | B | re-author | "No recommended duration limit exists" (buprenorphine, methadone) → `it is false that the clinician should set a duration-limit …` + the discontinuation-risk claim; new document |
| S59-17 | B re-author (c6) | B | re-author | as S59-16 for naltrexone; new document |
| S24-13 | B re-author (c3) | B | re-author | the meta-negation denies the requirement; DCC-Q2 |
| S28-02 | B re-author (c3) | B | re-author | restates(S24-13): through its target's document |
| S39-14 | B keep (c4) | B | keep | external (SAMHSA waiver law); superseded (`superseded S39-14 20221229`) |
| S59-02 | B re-author (c6) | B | keep | external (2021 exemption + waiver); superseded (`superseded S59-02 20221229`) |
| S59-11 | B re-author (c6) | B | keep | external (waiver law; naltrexone never needed one) |
| S59-18 | B re-author (c6) | B | keep | external (the April 2021 Practice Guidelines' exemption; a historical report) |
| S37-13 | B re-author (c4) | none | - | clinical need (D2 boundary), carried as `the patient does not require an opioid-taper` |
| S54-15 | B keep (c6) | none | - | a permission, carried as `may discontinue … without an opioid-taper` |
| S60-16 | B keep (c6) | none | - | a permission, carried as `may add … and may continue` |
| S56-09, S58-16 | B keep (c6) | none | - | "is not recommended … because of increased risks" = a recommendation against (prohibition boundary) |
| S26-11 | UNSURE (c3) | none | - | a third-party classification reported ("no longer considered a first-line treatment … (161)") |
| S38-09, S38-18, S50-09, S50-11, S50-12, S50-14, S51-02, S51-06, S51-08, S51-13, S51-14, S55-04, S56-01, S61-06 | C re-author (c4, c5, c6) | none | - | not root deontics: each directive's universal form was admitted before DC, so no condition was added to avoid a root fact; each added condition = a referent binding, an event context or a restates mapping |

Totals: B 10 (re-author 6 regions = 5 documents: s37-19, s59-14, rec02-imp15, s59-16 + s59-17 new; keep 4), A 0, C 0, none 917.

## Register (outside D2)

Fidelity leads → `.agent/deferred.md` "DCC census fidelity leads": S55-04 + S56-01 (the PDMP check conditioned on what it should find), S38-09 → S35-06, S38-18 → S35-12, S61-06 → B3-03 (restates targets narrower than the passage), S51-08 (an added management relation).

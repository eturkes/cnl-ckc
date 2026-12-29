// `ckc check` corpus mutants (.agent/archive/contracts/harness.md H6): the 36 M5.3 red
// mutants whose first violation lands before the SWI-Prolog stage (mutants.py
// `mutate`, byte for byte) + 3 `.agent/spec.md` shape plants + 1 ledger bundle-mismatch plant
// + 11 vocabulary.tsv row-law plants (`temporal-*`) + 35 table file plants (`temporal-v3-*`,
// `<name>.vocabulary.tsv.in`) + 4 c1 D4 plants (`vocabulary-*`). Each row mutates a
// fresh clone of HEAD and must end in its pinned rc with the pinned first
// violation: whole stderr when nonempty, else the last stdout line.
// CKC_CHECK_TEST_BIN selects a prebuilt executable.
#[path = "support/head.rs"]
mod head;

use std::fs;
use std::io::Read;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const G: &str = "guidelines/cdc-2022-opioid";
const DOC: &str = "guidelines/cdc-2022-opioid/pl/cdc2022-opioid-rec01-imp01.pl";
const COVERAGE: &str = "guidelines/cdc-2022-opioid/coverage.tsv";
const PROJECTION: &str = "guidelines/cdc-2022-opioid/audit/projection-notes.tsv";
const CENSUS: &str = "guidelines/cdc-2022-opioid/audit/census-map.tsv";
const MANIFEST: &str = "guidelines/cdc-2022-opioid/audit/review-manifest.tsv";
const LEDGER: &str = "guidelines/cdc-2022-opioid/audit/adjudication.tsv";
const ULEX: &str = "guidelines/cdc-2022-opioid/lexicon.ulex";
const SHADOW: &str = "guidelines/cdc-2022-opioid/audit/lexicon-shadow.tsv";
const EVIDENCE: &str = "guidelines/cdc-2022-opioid/source/box3-extraction.txt";
const SPEC: &str = ".agent/spec.md";
const VOCABULARY: &str = "guidelines/cdc-2022-opioid/vocabulary.tsv";
const DERIVED: &str = "guidelines/cdc-2022-opioid/audit/derived-entities.tsv";
const PART: &str = "release-manifest/guidelines/cdc-2022-opioid.tsv";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) -> Vec<u8> {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

fn lines(bytes: &[u8]) -> Vec<Vec<u8>> {
    bytes
        .split_inclusive(|&b| b == b'\n')
        .map(<[u8]>::to_vec)
        .collect()
}

fn replace(t: &Path, rel: &str, old: &[u8], new: &[u8]) {
    let data = fs::read(t.join(rel)).unwrap();
    let hits: Vec<usize> = (0..=data.len().saturating_sub(old.len()))
        .filter(|&i| data[i..].starts_with(old))
        .collect();
    assert_eq!(hits.len(), 1, "{rel}: anchor count");
    fs::write(
        t.join(rel),
        [&data[..hits[0]], new, &data[hits[0] + old.len()..]].concat(),
    )
    .unwrap();
}

fn append(t: &Path, rel: &str, data: &[u8]) {
    let mut bytes = fs::read(t.join(rel)).unwrap();
    bytes.extend_from_slice(data);
    fs::write(t.join(rel), bytes).unwrap();
}

fn truncate_to(t: &Path, rel: &str, keep: usize) {
    let mut bytes = fs::read(t.join(rel)).unwrap();
    bytes.truncate(keep);
    fs::write(t.join(rel), bytes).unwrap();
}

fn new_file(t: &Path, rel: &str, data: &[u8]) {
    let path = t.join(rel);
    assert!(fs::symlink_metadata(&path).is_err(), "{rel} exists");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, data).unwrap();
}

fn remove(t: &Path, rel: &str) {
    fs::remove_file(t.join(rel)).unwrap();
}

fn first_row(t: &Path, rel: &str) -> Vec<u8> {
    lines(&fs::read(t.join(rel)).unwrap())
        .into_iter()
        .find(|r| !r.starts_with(b"#"))
        .unwrap()
}

fn fields(row: &[u8]) -> Vec<Vec<u8>> {
    row.strip_suffix(b"\n")
        .unwrap()
        .split(|&b| b == b'\t')
        .map(<[u8]>::to_vec)
        .collect()
}

fn joined(fields: &[Vec<u8>]) -> Vec<u8> {
    let mut row = fields.join(&b'\t');
    row.push(b'\n');
    row
}

// Rewrites field `i` of the first data row of `rel`.
fn set_field(t: &Path, rel: &str, i: usize, value: &[u8]) {
    let row = first_row(t, rel);
    let mut f = fields(&row);
    f[i] = value.to_vec();
    replace(t, rel, &row, &joined(&f));
}

fn flip_first(field: &[u8]) -> Vec<u8> {
    [&[if field[0] != b'0' { b'0' } else { b'1' }], &field[1..]].concat()
}

fn ledger(t: &Path, commit: &[u8], date: &[u8], digest: Option<&[u8]>) {
    let f = fields(&first_row(t, MANIFEST));
    let row = joined(&[
        f[0].clone(),
        digest.map_or(f[f.len() - 1].clone(), <[u8]>::to_vec),
        commit.to_vec(),
        b"approved".to_vec(),
        b"parity".to_vec(),
        date.to_vec(),
        Vec::new(),
    ]);
    put_ledger(t, &row);
}
// One row in place of the ledger, which a review can have filled.
fn put_ledger(t: &Path, row: &[u8]) {
    let header = b"# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\n";
    fs::write(t.join(LEDGER), [header.as_slice(), row].concat()).unwrap();
}

const LEDGER_DATE: &[u8] = b"2026-09-14T00:00:00Z";

fn mutate(t: &Path, name: &str) {
    match name {
        name if name.starts_with("temporal-v3-") => {
            let input = root().join("tests/check-mutants").join(format!("{name}.vocabulary.tsv.in"));
            fs::write(t.join(VOCABULARY), fs::read(input).unwrap()).unwrap();
        }
        "temporal-header" => replace(t, VOCABULARY, b"# format: kind\tlemma\tvalue\n", b"# format: drift\n"),
        "temporal-no-rows" => {
            let header = lines(&fs::read(t.join(VOCABULARY)).unwrap())[..1].concat();
            truncate_to(t, VOCABULARY, header.len());
        }
        "temporal-final-newline" => {
            let len = fs::read(t.join(VOCABULARY)).unwrap().len();
            truncate_to(t, VOCABULARY, len - 1);
        }
        "temporal-field-count" => append(t, VOCABULARY, b"unit\tminute\n"),
        "temporal-lemma" => append(t, VOCABULARY, b"unit\tmy minute\tminute\n"),
        "temporal-unit-id" => append(t, VOCABULARY, b"unit\tfortnight\tfortnight\n"),
        "temporal-duplicate-noun" => append(t, VOCABULARY, b"unit\tday\tweek\n"),
        "temporal-role-id" => append(t, VOCABULARY, b"relation\tthrough\tthrough\n"),
        "temporal-duplicate-preposition" => append(t, VOCABULARY, b"relation\tfor\tafter\n"),
        "temporal-frame-lemma" => append(t, VOCABULARY, b"spacing\tevery\t\n"),
        "temporal-kind" => append(t, VOCABULARY, b"cadence\tdaily\tday\n"),
        // c1 D4: a `#` row is a comment ahead of every other row law; the retired name
        // is refused alone and beside the table.
        "vocabulary-comment-row" => append(t, VOCABULARY, b"# note\n"),
        "vocabulary-comment-precedence" => append(t, VOCABULARY, b"#unit\tday\tweek\n"),
        // contract dsp: a terminal obeys the character, and every refusal names it by its number.
        "vocabulary-hidden-control" => {
            let row = "superseded\ts99-99\t20240101 https://a.example/ Act\u{9b}2J\n";
            append(t, VOCABULARY, row.as_bytes())
        }
        "vocabulary-retired-alone" => {
            fs::rename(t.join(VOCABULARY), t.join(G).join("temporal.tsv")).unwrap();
        }
        "vocabulary-retired-beside" => {
            new_file(t, &format!("{G}/temporal.tsv"), &fs::read(t.join(VOCABULARY)).unwrap());
        }
        "fork-entry" => new_file(t, "vendor/000-parity", b"not a vendor directory\n"),
        // contract rsp D4: the tracked release manifest, one file a guideline
        "release-part-stale" => append(t, PART, b"label\tcdc2022-opioid-none\tunreviewed\n"),
        "release-part-missing" => remove(t, PART),
        "release-part-obsolete" => new_file(
            t,
            "release-manifest/guidelines/gone.tsv",
            b"member\tdata/guidelines/gone/README.md\t0\t1\n",
        ),
        "release-part-foreign" => new_file(t, "release-manifest/notes.txt", b"notes\n"),
        "release-part-link" => {
            remove(t, PART);
            symlink("../shared.tsv", t.join(PART)).unwrap();
        }
        "vendor-license" => replace(t, "vendor/clex/PROVENANCE", b"License: GPL-3.0-or-later\n", b""),
        "pristine-digest" => {
            let row = lines(&fs::read(t.join("vendor/clex/MANIFEST.sha256")).unwrap())[0].clone();
            replace(t, "vendor/clex/MANIFEST.sha256", &row, &flip_first(&row));
        }
        "compendium-issuer-unknown" => replace(
            t,
            ".agent/compendium.tsv",
            "Advisory Committee on Immunization Practices\tPrevention and Control of Seasonal Influenza with Vaccines: Recommendations of the Advisory Committee on Immunization Practices — United States, 2025–26 Influenza Season (2025)\t".as_bytes(),
            "Advisory Committee on Immunization Practices + A-Reviewer-Unknown\tPrevention and Control of Seasonal Influenza with Vaccines: Recommendations of the Advisory Committee on Immunization Practices — United States, 2025–26 Influenza Season (2025)\t".as_bytes(),
        ),
        "compendium-issuer-cpgs-no" => replace(
            t,
            ".agent/compendium.tsv",
            "Advisory Committee on Immunization Practices\tPrevention and Control of Seasonal Influenza with Vaccines: Recommendations of the Advisory Committee on Immunization Practices — United States, 2025–26 Influenza Season (2025)\t".as_bytes(),
            "Advisory Committee on Immunization Practices + Agency for Healthcare Research and Quality\tPrevention and Control of Seasonal Influenza with Vaccines: Recommendations of the Advisory Committee on Immunization Practices — United States, 2025–26 Influenza Season (2025)\t".as_bytes(),
        ),
        "compendium-sweep-count" => replace(
            t,
            ".agent/compendium.md",
            b"-> 67 eligible + 3 excluded",
            b"-> 68 eligible + 3 excluded",
        ),
        "compendium-source-owner" => replace(
            t,
            ".agent/compendium.md",
            b"| PubMed PMID 41505372; Immunize.org ACIP index |",
            b"| PubMed PMID 41505372; NCBI Bookshelf NBK1 |",
        ),
        "compendium-source-id" => replace(
            t,
            ".agent/compendium.md",
            b"| PubMed PMID 41505372; Immunize.org ACIP index |",
            b"| PubMed; Immunize.org ACIP index |",
        ),
        "agent-law-ignore" => replace(t, ".gitignore", b"/CLAUDE.local.md\n", b""),
        // One file of a directory: every other one would be tracked.
        "agent-law-ignore-file" => replace(t, ".gitignore", b"/.scratch/\n", b"/.scratch/x\n"),
        // A later line takes the pattern back: the file still holds it.
        "agent-law-unignore" => append(t, ".gitignore", b"!/CLAUDE.local.md\n"),
        "agent-law-header" => replace(t, ".claude/rules/vendor.md", b"---\npaths:\n", b"---\npaths: [\n"),
        "agent-law-indent" => replace(
            t,
            ".claude/rules/vendor.md",
            b"  - \"vendor/**\"\n",
            b"    - \"vendor/**\"\n",
        ),
        "agent-law-inline-import" => append(t, "CLAUDE.md", b"\nSee @README.md too.\n"),
        "agent-law-empty-check" => append(t, ".agent/deferred.md", b"- x Accept: \n"),
        "agent-law-help" => {
            let old = b"[doc(\"Build the release ckc program.\")]";
            replace(t, "justfile", old, b"[doc(\"Simply build the release ckc program.\")]")
        }
        // The clauses of both spellings are the same, so nothing after the text can tell.
        "ace-wording" => append(
            t,
            "guidelines/cdc-2022-opioid/ace/cdc2022-opioid-rec01.ace",
            b"If there is a clinician then the clinician should not prescribe an opioid.\n",
        ),
        // An adverb that ends otherwise: the guideline's table types it, so the sentence compiles.
        "ace-wording-adverb" => append(
            t,
            "guidelines/cdc-2022-opioid/ace/cdc2022-opioid-rec01.ace",
            b"If there is a clinician then the clinician should always avoid an opioid.\n",
        ),
        "agent-law-import" => replace(
            t,
            "CLAUDE.md",
            b"@.agent/spec.md\n",
            b"@.agent/spec.md\n@.agent/deferred.md\n",
        ),
        "agent-law-deferred" => replace(
            t,
            ".agent/deferred.md",
            b"Accept: typed below-parser",
            b"Check: typed below-parser",
        ),
        "agent-law-glob" => replace(t, ".claude/rules/vendor.md", b"  - \"vendor/**\"\n", b"  - vendor/**\n"),
        // Right under the heading: no ops.md edit below it moves the pinned line.
        "agent-law-path" => replace(
            t,
            ".claude/rules/ops.md",
            b"# Project operations\n\n",
            b"# Project operations\n\n- Run /home/fixture/x.\n",
        ),
        "agent-law-sign" => replace(
            t,
            ".claude/rules/ops.md",
            b"# Project operations\n",
            "# Project operations ⇒ x\n".as_bytes(),
        ),
        "agent-law-filler" => replace(t, "README.md", b"# cnl-ckc\n", b"# A Robust cnl-ckc\n"),
        "agent-law-queue" => append(
            t,
            ".agent/queue.md",
            b"- one | https://example.invalid/1 | in-progress\n- two | https://example.invalid/2 | in-progress\n",
        ),
        "fork-date-invalid" => replace(
            t,
            "vendor/ape/README.md",
            b"Modified 2026-08-06",
            b"Modified 0000-99-99",
        ),
        "fork-date-rewritten" => replace(
            t,
            "vendor/ape/README.md",
            b"Modified 2026-08-06",
            b"Modified 2026-08-07",
        ),
        // A pristine tree is checked by content, so an unusable import commit must not
        // stop the check before its digest law fires.
        "pristine-history-unread" => {
            replace(
                t,
                "vendor/clex/PROVENANCE",
                b"Import commit: ace2759c713c547fdd3a26f10095b2c370e69e77",
                b"Import commit: 0000000000000000000000000000000000000000",
            );
            let row = lines(&fs::read(t.join("vendor/clex/MANIFEST.sha256")).unwrap())[0].clone();
            replace(t, "vendor/clex/MANIFEST.sha256", &row, &flip_first(&row));
        }
        "adjudication-fixture-pin" => append(t, "tests/adjudication/green-absent-ledger/golden", b"\n"),
        "compendium-header-cr" => replace(
            t,
            ".agent/compendium.tsv",
            b"org\ttitle (year)\tURL\taccess\tstatus\tnotes\n",
            b"org\r\ttitle (year)\tURL\taccess\tstatus\tnotes\n",
        ),
        "compendium-org-class" => {
            let rows = lines(&fs::read(t.join(".agent/compendium.md")).unwrap());
            let hits: Vec<&Vec<u8>> = rows
                .iter()
                .filter(|r| r.starts_with(b"| Advisory Committee on Immunization Practices |"))
                .collect();
            assert_eq!(hits.len(), 1, "ACIP org row");
            let row = hits[0].clone();
            let text = String::from_utf8(row.clone()).unwrap().replace("| federal |", "| invalid |");
            replace(t, ".agent/compendium.md", &row, text.as_bytes());
        }
        "compendium-row-status" => {
            let row = lines(&fs::read(t.join(".agent/compendium.tsv")).unwrap())[1].clone();
            let mut f = fields(&row);
            f[4] = b"invalid".to_vec();
            replace(t, ".agent/compendium.tsv", &row, &joined(&f));
        }
        "spec-tasks-missing" => replace(t, SPEC, b"\n## Tasks\n", b"\n"),
        "spec-tick-sha" => replace(t, SPEC, b"\n## Tasks\n\n", b"\n## Tasks\n\n- [x] U9 parity unit\n"),
        "spec-tasks-last" => replace(t, SPEC, b"\n\n## Phase\n", b"\n- [ ] U9 parity unit\n\n## Phase\n"),
        "source-readme-missing" => remove(t, &format!("{G}/README.md")),
        "source-evidence-symlink" => {
            symlink("box3-extraction.txt", t.join(G).join("source/000-parity-link")).unwrap()
        }
        "pl-orphan" => new_file(t, &format!("{G}/pl/extra.txt"), b"extra\n"),
        "align-missing" => remove(t, &format!("{G}/align/cdc2022-opioid-rec01-imp01.tsv")),
        "prolog-index-orphan" => {
            new_file(t, "parity-mutant.pl", b"parity_mutant.\n");
            let blob = String::from_utf8(git(t, &["hash-object", "-w", "parity-mutant.pl"])).unwrap();
            let info = format!("100644,{},parity-mutant.pl", blob.trim());
            git(t, &["update-index", "--add", "--cacheinfo", &info]);
        }
        "projection-docid-join" => {
            let row = first_row(t, PROJECTION);
            let tail = &row[row.iter().position(|&b| b == b'\t').unwrap() + 1..];
            replace(t, PROJECTION, &row, &[b"parity-unknown\t".as_slice(), tail].concat());
        }
        "projection-header" => replace(
            t,
            PROJECTION,
            b"# format: docid<TAB>region<TAB>kept<TAB>dropped\n",
            b"# format: drift\n",
        ),
        "product-functor" => append(t, DOC, b"parity_mutant(x).\n"),
        "coverage-status" => set_field(t, COVERAGE, 4, b"invalid"),
        "coverage-file-outside" => set_field(t, COVERAGE, 1, b"elsewhere.txt"),
        // A second spelling of one file would count its regions beside a second census.
        "coverage-file-alias" => set_field(t, COVERAGE, 1, b"source/./box3-extraction.txt"),
        "coverage-hidden-control" => {
            set_field(t, COVERAGE, 3, "BOX 3 > \u{202e}Recommendation".as_bytes())
        }
        "coverage-evidence-hidden-control" => append(t, EVIDENCE, "\u{9b}2J\n".as_bytes()),
        "census-hidden-control" => set_field(t, CENSUS, 2, "mapped\u{202e}".as_bytes()),
        // Without the lexicon each of its rulings is stale.
        "lexicon-ruling-alone" => remove(t, ULEX),
        "compendium-org-pipe" => replace(
            t,
            ".agent/compendium.md",
            b"\n## Guidelines\n",
            b"\n| A | b\n\n## Guidelines\n",
        ),
        "coverage-self-restatement" => {
            let id = fields(&first_row(t, COVERAGE))[0].clone();
            set_field(t, COVERAGE, 4, &[b"restates(".as_slice(), &id, b")"].concat());
        }
        "census-header" => replace(
            t,
            CENSUS,
            b"# format: census<TAB>region<TAB>disposition\n",
            b"# format: drift\n",
        ),
        "manifest-digest" => {
            let f = fields(&first_row(t, MANIFEST));
            set_field(t, MANIFEST, 1, &flip_first(&f[1]));
        }
        "ledger-commit-absent" => ledger(t, &[b'f'; 40], LEDGER_DATE, None),
        "ledger-bundle-mismatch" => {
            // Today's digest beside a commit that held another ACE text of the document.
            let manifest = fs::read(t.join(MANIFEST)).unwrap();
            let own = lines(&manifest).into_iter();
            let own = own.map(|r| fields(&r)).find(|f| f[0] == b"cdc2022-opioid-s26-07").unwrap();
            let row = [b"cdc2022-opioid-s26-07\t", own[5].as_slice(), b"\ta1bcb8cd328cd54d04aa3597bd05dfaa57719341\tapproved\tparity\t2026-09-14T00:00:00Z\t\n"].concat();
            put_ledger(t, &row);
        }
        "ledger-commit-blank" => ledger(t, b"", LEDGER_DATE, None),
        "ledger-date" => ledger(t, b"", b"2026-02-30T00:00:00Z", None),
        "ledger-bad-digest" => ledger(t, b"", LEDGER_DATE, Some(&[b'g'; 64])),
        "lexicon-duplicate" => {
            let row = lines(&fs::read(t.join(ULEX)).unwrap())[0].clone();
            append(t, ULEX, &row);
        }
        "coverage-duplicate" => {
            let row = first_row(t, COVERAGE);
            replace(t, COVERAGE, &row, &[row.as_slice(), &row].concat());
        }
        "coverage-comment-after" => append(t, COVERAGE, b"# parity late comment\n"),
        "coverage-census-count" => replace(
            t,
            EVIDENCE,
            b"identify the 16 payloads below",
            b"identify the 17 payloads below",
        ),
        "coverage-evidence-symlink" => {
            let old = b"\tsource/box3-extraction.txt\t";
            let rows: Vec<Vec<u8>> = lines(&fs::read(t.join(COVERAGE)).unwrap())
                .into_iter()
                .filter(|r| r.windows(old.len()).any(|w| w == old))
                .collect();
            assert_eq!(rows.len(), 16, "box3 row count");
            for row in rows {
                let text = String::from_utf8(row.clone())
                    .unwrap()
                    .replace("\tsource/box3-extraction.txt\t", "\tsource/parity-evidence/box3.txt\t");
                replace(t, COVERAGE, &row, text.as_bytes());
            }
            let dir = t.join(G).join("source/parity-evidence");
            fs::create_dir(&dir).unwrap();
            symlink("../box3-extraction.txt", dir.join("box3.txt")).unwrap();
        }
        "lexicon-stale-ruling" => append(
            t,
            SHADOW,
            b"noun_sg(parity-shadow,parity-shadow,neutr)\tnoun_mass(parity-shadow,parity-shadow,neutr)\tparity\n",
        ),
        // The table's meaning of a word that documents spell: their review digests move.
        "manifest-word-rows" => replace(
            t,
            VOCABULARY,
            b"qualifier\ttypically\tusuality\n",
            b"qualifier\ttypically\tfocus\n",
        ),
        "projection-region-join" => set_field(t, PROJECTION, 1, b"B3-01"),
        "census-unknown-region" => set_field(t, CENSUS, 1, b"PARITY-MISSING"),
        "manifest-missing" => remove(t, MANIFEST),
        "lexicon-shadow-missing" => {
            let row = lines(&fs::read(t.join(SHADOW)).unwrap())[1].clone();
            replace(t, SHADOW, &row, b"");
        }
        "red-pin-missing" => remove(t, "tests/red/ape_messages--unknown-word.expect"),
        // DQ-D: the compiled `Every recommendation is relevant to a clinician.` as rec02 S12 —
        // a clinician per recommendation that every clinician condition reads.
        "derived-entity-unruled" => append(
            t,
            "guidelines/cdc-2022-opioid/pl/cdc2022-opioid-rec02.pl",
            b"guideline_entity(actual,'$guideline_id'(product,'cdc2022-opioid-rec02',12,ref(2),[A]),clinician,countable) :- guideline_entity(actual,A,recommendation,countable), guideline_cardinality(actual,A,na,eq,1).\n",
        ),
        // DQ1: formula plants appended to rec02 (`tests/check-mutants/<name>.pl.in`, fork-compiled).
        name if name.starts_with("formula-cycle-") => {
            let plant = fs::read(root().join(format!("tests/check-mutants/{name}.pl.in"))).unwrap();
            append(t, "guidelines/cdc-2022-opioid/pl/cdc2022-opioid-rec02.pl", &plant);
        }
        "derived-entity-stale" => append(
            t,
            DERIVED,
            b"cdc2022-opioid-rec02\t12\tclinician\tbe-edge\ta row naming no flagged entity\n",
        ),
        "derived-entity-header" => replace(
            t,
            DERIVED,
            b"# format: docid\tsentence\tnoun\tclass\treason\n",
            b"# format: docid\tnoun\n",
        ),
        other => panic!("unknown mutant {other}"),
    }
}

// 180 s cap: a mutant the checker misses runs on into the SWI-Prolog stage.
fn check(program: &Path, tree: &Path, swipl: Option<&Path>) -> Result<Output, String> {
    let mut command = Command::new(program);
    command
        .arg("check")
        .current_dir(tree)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(swipl) = swipl {
        command.env("SWIPL", swipl);
    }
    let mut child = command.spawn().unwrap();
    let mut pipes = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let out = std::thread::spawn(move || {
        let (mut a, mut b) = (Vec::new(), Vec::new());
        let err = std::thread::spawn(move || {
            pipes.1.read_to_end(&mut b).unwrap();
            b
        });
        pipes.0.read_to_end(&mut a).unwrap();
        (a, err.join().unwrap())
    });
    let deadline = Instant::now() + Duration::from_secs(180);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            let (stdout, stderr) = out.join().unwrap();
            return Ok(Output {
                status,
                stdout,
                stderr,
            });
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("timeout 180 s (no violation before the SWI-Prolog stage)".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn first_violation(out: &Output) -> Vec<u8> {
    if out.status.code() == Some(0) {
        Vec::new()
    } else if !out.stderr.is_empty() {
        out.stderr.clone()
    } else {
        lines(&out.stdout).pop().unwrap_or_default()
    }
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn program() -> PathBuf {
    std::env::var_os("CKC_CHECK_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")))
}

// A SWI-Prolog of the pinned version that ends a run at the APE stage build, the first step past the
// repository's laws.
fn stage_stop(dir: &Path) -> PathBuf {
    let swipl = dir.join("swipl");
    let script = "#!/bin/sh\n[ \"$1\" = --version ] && { echo 'SWI-Prolog version 11.0.4 for x86_64-linux'; exit 0; }\necho 'fake swipl: stage build' >&2\nexit 3\n";
    fs::write(&swipl, script).unwrap();
    fs::set_permissions(&swipl, fs::Permissions::from_mode(0o755)).unwrap();
    swipl
}

fn clone_head(dir: &Path, name: &str) -> (PathBuf, String) {
    head::clone_head(&root(), &program(), dir, name)
}

#[test]
fn check_mutant_battery() {
    let program = program();
    let suite = root().join("tests/check-mutants");
    let scratch = Scratch(root().join(format!("rust/target/check-mutants/{}", std::process::id())));
    let _ = fs::remove_dir_all(&scratch.0);
    fs::create_dir_all(&scratch.0).unwrap();
    let table = fs::read_to_string(suite.join("cases.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = table
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
        .collect();
    // One row a pin: a repeated row leaves another plant without a run. `s2.tsv` = `s2_compiler`'s rows.
    let theirs = fs::read_to_string(suite.join("s2.tsv")).unwrap();
    let theirs = theirs.lines().filter(|l| !l.starts_with('#'));
    let theirs = theirs.map(|l| l.split('\t').nth(1).unwrap());
    let mut named: Vec<_> = rows.iter().map(|r| r[0]).chain(theirs).collect();
    named.sort();
    let mut pins: Vec<_> = fs::read_dir(&suite)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter_map(|n| Some(n.strip_suffix(".expect")?.to_owned()))
        .collect();
    pins.sort();
    assert_eq!(named, pins);
    let count = |prefix: &str| rows.iter().filter(|r| r[0].starts_with(prefix)).count();
    let (files, c1, dq) = (
        count("temporal-v3-"),
        count("vocabulary-"),
        count("derived-entity-"),
    );
    let cy = count("formula-cycle-");
    let parts = count("release-part-");
    assert_eq!(
        rows.len() - files - c1 - dq - cy - parts,
        82,
        "tests/check-mutants repository row count"
    );
    assert_eq!(dq, 3, "tests/check-mutants derived-entity plant count");
    assert_eq!(cy, 4, "tests/check-mutants formula-cycle plant count");
    assert_eq!(parts, 5, "tests/check-mutants release-part plant count");
    let q13 = count("temporal-v3-q13-");
    assert_eq!(files - q13, 21, "tests/check-mutants q12 file-plant count");
    assert_eq!(q13, 14, "tests/check-mutants q13 file-plant count");
    assert_eq!(c1, 5, "tests/check-mutants c1 + dsp plant count");
    // Each worker clones HEAD once, then per row: mutate → check → reset + clean
    // back to HEAD (a fresh checkout per row costs ~10× the check itself).
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(4));
    std::thread::scope(|scope| {
        for w in 0..workers {
            let (scratch, rows, next, failures, suite, program) =
                (&scratch, &rows, &next, &failures, &suite, &program);
            scope.spawn(move || {
                let (tree, head) = clone_head(&scratch.0, &format!("worker-{w}"));
                while let Some(row) = rows.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let (name, rc) = (row[0], row[2].parse::<i32>().unwrap());
                    mutate(&tree, name);
                    let expect = fs::read(suite.join(format!("{name}.expect"))).unwrap();
                    let verdict = match check(program, &tree, None) {
                        Err(e) => Some(e),
                        Ok(out)
                            if out.status.code() != Some(rc) || first_violation(&out) != expect =>
                        {
                            Some(format!(
                                "rc {:?} expected {rc}, first violation {:?}",
                                out.status.code(),
                                String::from_utf8_lossy(&first_violation(&out))
                            ))
                        }
                        Ok(_) => None,
                    };
                    if let Some(v) = verdict {
                        failures.lock().unwrap().push(format!("{name}: {v}"));
                    }
                    git(&tree, &["reset", "-q", "--hard", &head]);
                    git(&tree, &["clean", "-q", "-f", "-d", "-x"]);
                    assert!(
                        git(&tree, &["status", "--porcelain", "--ignored"]).is_empty(),
                        "{name}: reset left changes"
                    );
                }
            });
        }
    });
    let mut failures = failures.into_inner().unwrap();
    failures.sort();
    assert!(
        failures.is_empty(),
        "check mutants: {} of {} failed:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

// A kill skips the `ckc check` scratch Drop: a leftover whose creator pid is gone
// must neither stop the run nor outlive it. The fake swipl ends the run at the APE
// stage build, the first step past the scratch.
// A colleague's ledger rows join the line (REFERENCE § Releasing, "To review with a
// colleague"): a row naming a commit of the line's history passes adjudication (the fake swipl
// then ends the run at the APE stage build); a row naming a commit of the colleague's own clone
// that HEAD does not contain is refused, though its bundle there matches (same tree).
#[test]
fn colleague_ledger_rows_join_the_line() {
    let scratch = Scratch(root().join(format!(
        "rust/target/check-colleague/{}",
        std::process::id()
    )));
    let _ = fs::remove_dir_all(&scratch.0);
    fs::create_dir_all(&scratch.0).unwrap();
    let swipl = stage_stop(&scratch.0);
    let (joined, head) = clone_head(&scratch.0, "joined");
    ledger(&joined, head.as_bytes(), LEDGER_DATE, None);
    let out = check(&program(), &joined, Some(&swipl)).unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        (out.status.code(), String::from_utf8_lossy(&out.stderr)),
        (Some(3), "fake swipl: stage build\n".into()),
        "joined: stdout {stdout}"
    );
    assert!(
        stdout.contains(
            "ckc: adjudication cdc-2022-opioid approved=1 rejected=0 contested=0 stale=0 "
        ),
        "joined: stdout {stdout}"
    );
    let (off, _) = clone_head(&scratch.0, "off-line");
    let side = Command::new("git")
        .args([
            "commit-tree",
            "HEAD^{tree}",
            "-p",
            "HEAD",
            "-m",
            "a colleague's local commit",
        ])
        .current_dir(&off)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "colleague")
        .env("GIT_AUTHOR_EMAIL", "colleague@localhost")
        .env("GIT_COMMITTER_NAME", "colleague")
        .env("GIT_COMMITTER_EMAIL", "colleague@localhost")
        .output()
        .unwrap();
    assert!(
        side.status.success(),
        "commit-tree: {}",
        String::from_utf8_lossy(&side.stderr)
    );
    let side = String::from_utf8(side.stdout).unwrap();
    let side = side.trim();
    ledger(&off, side.as_bytes(), LEDGER_DATE, None);
    let out = check(&program(), &off, Some(&swipl)).unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        (out.status.code(), out.stderr.is_empty(), stdout.lines().last()),
        (
            Some(1),
            true,
            Some(format!("ckc: adjudication: ledger row 2 commit is not HEAD or an ancestor of HEAD: {side}").as_str())
        ),
        "off-line: stdout {stdout}"
    );
}

// Review-history cost: a ledger over 50 commits (one row a document + 50 more for the first one, so any
// document count works) costs one history read + one derivation a distinct commit, none of which a
// second run over the memo repeats; each red ledger keeps the verdict of its first bad row. A `git`
// wrapper logs each git process. One commit edits a document, one has no guideline, the others repeat
// their parent's tree; a tag's id is a commit the fast path leaves over.
#[test]
fn recorded_commits_are_read_once() {
    let scratch = Scratch(root().join(format!("rust/target/check-history/{}", std::process::id())));
    let _ = fs::remove_dir_all(&scratch.0);
    fs::create_dir_all(&scratch.0).unwrap();
    let (tree, head) = clone_head(&scratch.0, "tree");
    let real = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let (log, memo, bin) = (
        scratch.0.join("log"),
        scratch.0.join("memo"),
        scratch.0.join("bin"),
    );
    fs::create_dir(&bin).unwrap();
    fs::write(
        bin.join("git"),
        format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            real.trim()
        ),
    )
    .unwrap();
    fs::set_permissions(bin.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let commit = |args: &[&str]| {
        let named = ["-c", "user.name=hist", "-c", "user.email=hist@localhost"];
        let out = git(&tree, &[&named[..], args].concat());
        String::from_utf8(out).unwrap().trim().to_owned()
    };
    let digests = || -> Vec<(String, String)> {
        String::from_utf8(fs::read(tree.join(MANIFEST)).unwrap())
            .unwrap()
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| {
                let f: Vec<_> = l.split('\t').collect();
                (f[0].to_owned(), f[5].to_owned())
            })
            .collect()
    };
    let before = digests();
    let mut tip = head;
    let mut line = vec![];
    for i in 0..50 {
        if i == 25 {
            append(&tree, &format!("{G}/ace/{}.ace", before[0].0), b"\n");
            let manifest = Command::new(program())
                .args(["review-manifest", "cdc-2022-opioid"])
                .current_dir(&tree)
                .output()
                .unwrap();
            assert!(manifest.status.success());
            commit(&["commit", "-qam", "edit"]);
            tip = commit(&["rev-parse", "HEAD"]);
        } else {
            tip = commit(&["commit-tree", "HEAD^{tree}", "-p", &tip, "-m", "same tree"]);
            commit(&["reset", "-q", "--soft", &tip]);
        }
        line.push(tip.clone());
    }
    let after = digests();
    assert_ne!(before[0], after[0]);
    assert_eq!(before[1..], after[1..]);
    let empty = commit(&["hash-object", "-t", "tree", "-w", "/dev/null"]);
    let bare = commit(&["commit-tree", &empty, "-p", &tip, "-m", "no guideline"]);
    tip = commit(&["commit-tree", "HEAD^{tree}", "-p", &bare, "-m", "again"]);
    commit(&["reset", "-q", "--soft", &tip]);
    commit(&["tag", "-a", "-m", "a tag", "viewed", &line[0]]);
    let tag = commit(&["rev-parse", "refs/tags/viewed"]);
    assert_ne!(tag, line[0]);
    // Row = (document, day, digest, commit); sorted as the ledger law asks.
    type Row = (String, usize, String, String);
    let docs = before.len();
    let mut rows: Vec<Row> = (0..docs + 50)
        .map(|i| {
            let at = i % 50;
            let (docid, digest) =
                &(if at < 25 { &before } else { &after })[i % docs * usize::from(i < docs)];
            (docid.clone(), i, digest.clone(), line[at].clone())
        })
        .collect();
    rows.sort();
    assert!(
        rows.iter()
            .any(|r| r.0 == before[0].0 && r.2 == before[0].1)
    );
    assert!(rows.iter().any(|r| r.0 == after[0].0 && r.2 == after[0].1));
    let run = |rows: &[Row], warm: bool| {
        let mut text = String::from(
            "# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\n",
        );
        for (docid, day, digest, commit) in rows {
            let date = format!(
                "{}-{:02}-{:02}",
                2000 + day / 336,
                day / 28 % 12 + 1,
                day % 28 + 1
            );
            text += &format!("{docid}\t{digest}\t{commit}\tapproved\tparity\t{date}T00:00:00Z\t\n");
        }
        fs::write(tree.join(LEDGER), text).unwrap();
        fs::write(&log, "").unwrap();
        let out = Command::new(program())
            .args(["check", "guideline", "cdc-2022-opioid"])
            .current_dir(&tree)
            .env("PATH", &path)
            .env("SWIPL", "/bin/false")
            .env(
                "CKC_MEMO",
                if warm { memo.as_os_str() } else { "".as_ref() },
            )
            .output()
            .unwrap();
        let mut runs = std::collections::BTreeMap::new();
        for name in fs::read_to_string(&log).unwrap().lines() {
            *runs.entry(name.to_owned()).or_insert(0) += 1;
        }
        let stdout = String::from_utf8(out.stdout).unwrap();
        let verdict = stdout
            .lines()
            .find(|l| l.starts_with("ckc: adjudication"))
            .unwrap_or(&stdout)
            .to_owned();
        (verdict, runs)
    };
    let runs = |names: &[(&str, i32)]| names.iter().map(|(n, c)| (n.to_string(), *c)).collect();
    let green = format!(
        "ckc: adjudication cdc-2022-opioid approved={docs} rejected=0 contested=0 stale=0 \
         unreviewed=0 decisions={}",
        docs + 50
    );
    let whole = runs(&[("archive", 50), ("rev-list", 1)]);
    assert_eq!(run(&rows, false), (green.clone(), whole));
    let red = |edit: &dyn Fn(&mut Vec<Row>), warm: bool| {
        let mut rows = rows.clone();
        edit(&mut rows);
        run(&rows, warm).0
    };
    let (gid, absent) = ("cdc-2022-opioid", "f".repeat(40));
    let at = |i: usize, what: &str| format!("ckc: adjudication: ledger row {} {what}", i + 2);
    let (docid, viewed) = (rows[300].0.clone(), rows[300].3.clone());
    let mismatch = at(
        300,
        &format!("digest mismatch at recorded commit: {docid} {viewed}"),
    );
    let flip = |rows: &mut Vec<Row>| {
        rows[300].2 = String::from_utf8(flip_first(rows[300].2.as_bytes())).unwrap()
    };
    // The stored digests serve every ledger: a row they contradict stays red on a warm memo.
    for warm in [false, true, true] {
        assert_eq!(red(&flip, warm), mismatch);
    }
    assert_eq!(run(&rows, true), (green.clone(), runs(&[("rev-list", 1)])));
    // The first bad row decides, whichever commit fails first.
    let bared = format!("ckc: adjudication: ledger commit lacks guideline tree: {gid} {bare}");
    let missing = at(299, &format!("commit absent from repository: {absent}"));
    for (first, after, expected) in [
        (None, Some(&bare), &mismatch),
        (Some(&bare), Some(&absent), &bared),
        (Some(&absent), None, &missing),
    ] {
        let plant = |rows: &mut Vec<Row>| {
            flip(rows);
            for (i, commit) in [(299, first), (301, after)] {
                if let Some(commit) = commit {
                    rows[i].3 = commit.clone();
                }
            }
        };
        assert_eq!(red(&plant, true), *expected);
    }
    // A tag's id is no id of the history, though git reads a commit of the line there.
    for row in rows.iter_mut().filter(|r| r.3 == line[0]) {
        row.3 = tag.clone();
    }
    let whole = runs(&[
        ("archive", 50),
        ("cat-file", 1),
        ("merge-base", 1),
        ("rev-list", 1),
    ]);
    assert_eq!(run(&rows, false), (green.clone(), whole));
}

// Contract id2 D2 + P2, the `check` frame: an identifier-1 document or `v1` question stops
// `ckc check` at its release stage (stdout `ckc: dist: schema-identifier <path>`, rc 1), ahead of
// manifest drift + the per-document stage. The plant re-derives the review manifest (adjudication
// precedes the release stage) and is committed (the release derivation reads HEAD).
#[test]
fn old_identifier_products_stop_check_at_the_release_stage() {
    let scratch = Scratch(root().join(format!(
        "rust/target/check-identifier/{}",
        std::process::id()
    )));
    let _ = fs::remove_dir_all(&scratch.0);
    fs::create_dir_all(&scratch.0).unwrap();
    let swipl = stage_stop(&scratch.0);
    let first = |dir: &str| {
        let mut names: Vec<_> = fs::read_dir(root().join(dir))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n.ends_with(".pl"))
            .collect();
        names.sort();
        format!("{dir}/{}", names[0])
    };
    for (name, rel, old, new) in [
        (
            "document",
            first("guidelines/cdc-2022-opioid/pl"),
            "\nguideline_schema_version(2).\n",
            "\nguideline_schema_version(1).\n",
        ),
        (
            "question",
            first("guidelines/cdc-2022-opioid/queries/pl"),
            "\n'$guideline_query'(v2,",
            "\n'$guideline_query'(v1,",
        ),
    ] {
        let (tree, _) = clone_head(&scratch.0, name);
        replace(&tree, &rel, old.as_bytes(), new.as_bytes());
        let manifest = Command::new(program())
            .args(["review-manifest", "cdc-2022-opioid"])
            .current_dir(&tree)
            .output()
            .unwrap();
        assert!(
            manifest.status.success(),
            "{name}: review-manifest: {}",
            String::from_utf8_lossy(&manifest.stderr)
        );
        git(
            &tree,
            &[
                "-c",
                "user.name=id2",
                "-c",
                "user.email=id2@localhost",
                "commit",
                "-qam",
                "identifier-1 plant",
            ],
        );
        let out = check(&program(), &tree, Some(&swipl)).unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            (
                out.status.code(),
                out.stderr.is_empty(),
                stdout.lines().last()
            ),
            (
                Some(1),
                true,
                Some(format!("ckc: dist: schema-identifier {rel}").as_str())
            ),
            "{name}: stdout {stdout}"
        );
    }
}

// The suites' clone of a two-guideline repository = HEAD's own tree again, the manifest included: its
// files stay one guideline's at any corpus size, + every law that holds at HEAD holds there (contract sto D3).
#[test]
fn a_clone_keeps_one_guideline() {
    let scratch = Scratch(root().join(format!("rust/target/check-clone/{}", std::process::id())));
    let _ = fs::remove_dir_all(&scratch.0);
    fs::create_dir_all(&scratch.0).unwrap();
    let (two, head) = clone_head(&scratch.0, "two");
    for (from, to) in [
        (G, "guidelines/second"),
        (PART, "release-manifest/guidelines/second.tsv"),
    ] {
        let copied = Command::new("cp")
            .args(["-r", from, to])
            .current_dir(&two)
            .status()
            .unwrap();
        assert!(copied.success());
    }
    git(&two, &["add", "-A"]);
    let identity = ["-c", "user.name=sto", "-c", "user.email=sto@localhost"];
    git(
        &two,
        &[&identity[..], &["commit", "-qm", "a second guideline"]].concat(),
    );
    let (one, bounded) = head::clone_head(&two, &program(), &scratch.0, "one");
    let id = |dir: &Path, rev: &str| {
        String::from_utf8(git(dir, &["rev-parse", rev]))
            .unwrap()
            .trim()
            .to_owned()
    };
    assert_eq!(id(&one, "HEAD"), bounded);
    assert_eq!(id(&one, "HEAD^"), id(&two, "HEAD"));
    assert_eq!(
        id(&one, "HEAD^{tree}"),
        id(&two, &format!("{head}^{{tree}}"))
    );
    assert!(git(&one, &["status", "--porcelain", "--ignored"]).is_empty());
}

#[test]
fn check_scratch_leftover() {
    let scratch = Scratch(root().join(format!("rust/target/check-scratch/{}", std::process::id())));
    let _ = fs::remove_dir_all(&scratch.0);
    fs::create_dir_all(&scratch.0).unwrap();
    let (tree, _) = clone_head(&scratch.0, "tree");
    let mut child = Command::new("true").spawn().unwrap();
    let gone = child.id();
    child.wait().unwrap();
    for name in [format!(".goal.tmp.{gone}"), format!(".goal.tmp.{gone}.0")] {
        new_file(&tree, &format!("{name}/ape-stage/leftover"), b"x");
    }
    let swipl = stage_stop(&scratch.0);
    let out = check(&program(), &tree, Some(&swipl)).unwrap();
    assert_eq!(
        (out.status.code(), String::from_utf8_lossy(&out.stderr)),
        (Some(3), "fake swipl: stage build\n".into()),
        "stdout {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let left: Vec<_> = fs::read_dir(&tree)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(".goal.tmp."))
        .collect();
    assert!(left.is_empty(), "scratch left: {left:?}");
}

// Contract rvk P5–P9: lexicon facts, review digests, record links, written term sizes + prefix offsets.
// CKC_RVK_ROOT selects the repository with its built rust/target/release/ckc (default: this one).
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "support/copy_tree.rs"]
mod copy;
#[path = "support/prop.rs"]
mod prop;
#[path = "support/review_manifest.rs"]
mod review;

const G: &str = "guidelines/alpha";
const LEDGER: &str = "guidelines/alpha/audit/adjudication.tsv";
const SEEDS: &str = "tests/v1/q18-k1-001";

fn root() -> PathBuf {
    std::env::var_os("CKC_RVK_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .canonicalize()
        .unwrap()
}
fn ckc() -> PathBuf {
    root().join("rust/target/release/ckc")
}
fn hash(s: impl AsRef<[u8]>) -> String {
    Sha256::digest(s)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

struct Repo(PathBuf);
impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
impl Repo {
    fn empty() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let base = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../target")
            .canonicalize()
            .unwrap();
        let dir = base.join(format!(
            "rvk-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn site() -> Self {
        let r = Self::empty();
        copy::copy_tree(&root().join("tests/ui/green/verdicts/tree"), &r.0);
        r
    }
    fn command(&self) -> Command {
        let mut c = Command::new(ckc());
        c.current_dir(&self.0)
            .env("TMPDIR", &self.0)
            .env("GIT_CEILING_DIRECTORIES", self.0.parent().unwrap());
        c
    }
    fn write(&self, path: &str, bytes: impl AsRef<[u8]>) {
        fs::write(self.0.join(path), bytes).unwrap();
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }
    fn get(&self, args: &[&str]) -> String {
        let out = self.command().args(args).output().unwrap();
        assert!(
            out.status.success() && out.stderr.is_empty(),
            "{args:?}: {out:?}"
        );
        String::from_utf8(out.stdout).unwrap()
    }
}

fn seed(name: &str) -> String {
    fs::read_to_string(root().join(SEEDS).join(format!("{name}.pl.in"))).unwrap()
}
fn doc_header() -> String {
    seed("document-ulex-none-vocabulary-none")
        .split_once("% S1:")
        .unwrap()
        .0
        .to_owned()
}

// A small local Clex makes shadow and redundancy independent of future vocabulary changes.
fn lex_site() -> Repo {
    let r = Repo::empty();
    copy::copy_tree(&root().join("tests/ui/red/verdict-ok-create/tree"), &r.0);
    // The UI-only tree needs the earlier check stages (ldg_acceptance's three-document site).
    fs::create_dir(r.0.join(G).join("align")).unwrap();
    for doc in ["a-10", "a-2", "z"] {
        r.write(&format!("{G}/align/{doc}.tsv"), "");
        let path = format!("{G}/pl/{doc}.pl");
        let pl = r.read(&path);
        r.write(
            &path,
            pl.strip_suffix(&format!("fixture_fact('{doc}').\n"))
                .unwrap(),
        );
    }
    r.write(
        "guidelines/alpha/audit/census-map.tsv",
        "# format: census<TAB>region<TAB>disposition\np001.C01\tr1\tmapped\n",
    );
    fs::create_dir_all(r.0.join("vendor/clex")).unwrap();
    r.write(
        "vendor/clex/clex_lexicon.pl",
        "noun_pl(patients,patient,human).\nnoun_sg(last,last,neutr).\n",
    );
    r
}
fn check_lexicon(r: &Repo, rows: &str) -> Output {
    r.write("guidelines/alpha/lexicon.ulex", format!("{rows}\n"));
    r.command()
        .env("SWIPL", "/bin/false")
        .args(["check", "guideline", "alpha"])
        .output()
        .unwrap()
}
fn lex(r: &Repo, rows: &str) -> String {
    let out = check_lexicon(r, rows);
    assert_eq!(out.status.code(), Some(1), "{rows:?}: {out:?}");
    assert!(out.stderr.is_empty(), "{rows:?}: {out:?}");
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .last()
        .unwrap()
        .to_owned()
}

fn lex_ok(r: &Repo, rows: &str) {
    let out = check_lexicon(r, rows);
    assert_eq!(out.status.code(), Some(2), "{rows:?}: {out:?}");
    assert_eq!(
        out.stderr,
        b"ckc: swipl-version: version probe failed: /bin/false\n"
    );
    let meter = format!(
        "ckc: lexicon ok guidelines/alpha/lexicon.ulex {} entries ",
        rows.lines().count()
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(&meter),
        "{rows:?}: {out:?}"
    );
}

#[test]
fn p5_clex_reads_empty_atoms_but_not_escapes() {
    // The meter counts source facts, not decoded entries. Probe actual membership through shadows.
    let r = lex_site();
    let clex = "vendor/clex/clex_lexicon.pl";
    let row = "noun_sg(inspect,thing,neutr).";
    r.write(clex, "noun_sg(inspect,'',neutr).\n");
    assert!(lex(&r, row).starts_with("ckc: lexicon-shadow:"));
    r.write(clex, "noun_sg(inspect,'x\\n',neutr).\n");
    lex_ok(&r, row);
}

// SWI reads the actual line, as data. Reject a second term, a variable or a non-atom anywhere.
fn swi_fields(r: &Repo, row: &str) -> Vec<String> {
    r.write("line", format!("{row}\n"));
    let goal = r"open(line,read,S,[encoding(utf8)]),read_term(S,F,[]),read_term(S,end_of_file,[]),close(S),
        compound_name_arguments(F,K,[A,B|Rest]),maplist(atom,[A,B|Rest]),
        forall(member(X,[K,A,B|Rest]),format('~a~n',[X]))";
    let out = Command::new("swipl")
        .current_dir(&r.0)
        .args(["-q", "-f", "none", "-F", "none", "-g", goal, "-t", "halt"])
        .output()
        .unwrap();
    assert!(
        out.status.success() && out.stderr.is_empty(),
        "{row:?}: {out:?}"
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn p5_swi_and_normalized_verdicts() {
    let r = lex_site();
    for surface in ["patients", "'patients'", " patients", " 'patients' "] {
        for lemma in ["patient", "'patient'", " patient "] {
            let row = format!("noun_pl({surface},{lemma},neutr).");
            assert_eq!(
                swi_fields(&r, &row),
                ["noun_pl", "patients", "patient", "neutr"]
            );
            let verdict = lex(&r, &row);
            assert_eq!(
                verdict,
                format!(
                    "ckc: lexicon-shadow: clex shares surface without ruling: {row} vs noun_pl(patients,patient,human)"
                )
            );
            let same = row.replace("neutr", "human");
            assert!(
                lex(&r, &same).starts_with("ckc: lexicon-redundant:"),
                "{same}"
            );
            let fresh = row.replace("patients", "visitors");
            let duplicate = lex(&r, &format!("noun_pl(visitors,patient,neutr).\n{fresh}"));
            assert_eq!(
                duplicate,
                format!("ckc: lexicon-duplicate: entry repeated in lexicon: {fresh}")
            );
        }
    }
}

#[test]
fn p5_swi_lemma_decides_liveness() {
    // The ACE spells only inspect; the other surface lives exactly when its lemma is shared.
    let r = lex_site();
    let used = "noun_sg(inspect,thing,neutr).";
    for s in ["things", "'things'", " things "] {
        for l in ["thing", "'thing'", " thing ", "other", "'other'"] {
            let row = format!("noun_pl({s},{l},neutr).");
            let fields = swi_fields(&r, &row);
            let rows = format!("{used}\n{row}");
            if fields[2] == "thing" {
                lex_ok(&r, &rows);
            } else {
                assert_eq!(
                    lex(&r, &rows),
                    format!(
                        "ckc: lexicon-dead-lexeme: no ace document references: {}",
                        fields[1]
                    )
                );
            }
        }
    }
}

#[test]
fn p5_valid_facts_have_one_reading() {
    let r = lex_site();
    let last = "noun_sg(last,last,human).";
    let shadow = "ckc: lexicon-shadow: clex shares surface without ruling: noun_sg(last,last,human). vs noun_sg(last,last,neutr)";
    assert_eq!(lex(&r, last), shadow);
    let valid = |row: &str| {
        let fields = swi_fields(&r, row);
        let expected = format!("{}({})", fields[0], fields[1..].join(","));
        assert_eq!(
            row.strip_suffix('.')
                .unwrap()
                .replace([' ', '\t', '\''], ""),
            expected
        );
        assert_eq!(lex(&r, &format!("{row}\n{last}")), shadow, "{row}");
    };
    for row in [
        "a(b,c).",
        "kind_A1( vX9_ , lemma , x , y ).",
        "prep('X','').",
        "prep('x.y','?!').",
        "prep(\tx,\t'x'\t).",
        "prep('','').",
        "noun_sg('À','漢',neutr).",
        "noun_sg('éclair','naïve-patient',neutr).",
    ] {
        valid(row);
    }
    prop::check(
        12,
        (
            "[a-z][A-Z_0-9a-z]{0,9}",
            "[a-z][a-z_0-9]{0,9}",
            proptest::bool::ANY,
            proptest::bool::ANY,
        ),
        |(s, l, a, b)| {
            let spell = |name: String, q| if q { format!("'{name}'") } else { name };
            valid(&format!("prep( {}, {} ).", spell(s, a), spell(l, b)));
            Ok(())
        },
    );
}

#[test]
fn p5_malformed_before_shadow() {
    let r = lex_site();
    for row in [
        "noun_pl(patients,patient,x(y)).",
        "noun_pl(patients,patient,3).",
        "noun_pl(patients,patient,X).",
        "noun_pl(patients,patient,).",
        "noun_pl('patients',patient,'x y').",
        "noun_pl(patients).",
        "noun_pl().",
        "prep(x,y). prep(a,b).",
        "prep(x,y)",
        "prep(x,y)..",
        "'prep'(x,y).",
        // SWI-Prolog reads no term here, or (a lone carriage return) the row above once more.
        "prep(\u{a0}x,y).",
        "prep(x\u{2002},y).",
        "prep(\u{1c}x,y).",
        "prep(\rx,y).",
        "prep(x,y\u{b}).",
        "\u{a0}prep(x,y).",
        "prep(x,y).\u{c}",
        "Prep(x,y).",
        "p-r(x,y).",
        "a(_x,y).",
        "a(é,y).",
        "a(x,'y'z).",
        "a('x''y',z).",
        r"a('x\'y',z).",
        r"a(x,'\n').",
        "a('x,y',z).",
        "a(x,'y(').",
        "a(x,'y)').",
        "a(x,'y\t').",
        "a(x,'y\x01').",
        "a(x,'y\x7f').",
        "a(x,'\u{a0}').",
        "a(x,'°').",
        "a(x,'¿').",
    ] {
        // a violation line spells a carriage return, which would hide its start on a terminal
        assert_eq!(
            lex(&r, row),
            format!(
                "ckc: lexicon-entry: malformed entry: {}",
                row.replace('\r', r"\r")
            )
        );
    }
}

#[test]
fn p5_normalized_faults_precede_the_grammar() {
    let r = lex_site();
    // The whole-file hidden-character rule runs before the line grammar.
    assert_eq!(
        lex(&r, "a(x,'\u{80}')."),
        "ckc: lexicon-file: hidden control U+0080 in guidelines/alpha/lexicon.ulex"
    );
    let malformed = "noun_pl(pa tients,patient,human).";
    assert!(lex(&r, malformed).starts_with("ckc: lexicon-redundant:"));
    let duplicate = "prep(x,one).\nprep(x,o ne).";
    assert!(lex(&r, duplicate).starts_with("ckc: lexicon-duplicate:"));
}

// vbd L1–L3: rows sorted by bytes, one LF between them. The frame noun alone selects its row.
fn bundle(r: &Repo, rows: &[&str], own: &[&str]) -> String {
    r.write(
        "guidelines/alpha/vocabulary.tsv",
        format!("# format: kind\tlemma\tvalue\n{}\n", rows.join("\n")),
    );
    review::derive(&ckc(), &r.0.join(G));
    let text = r.read("guidelines/alpha/audit/review-manifest.tsv");
    let row = text.lines().find(|s| s.starts_with("approved\t")).unwrap();
    let [doc, ace, coverage, payload, words, review]: [&str; 6] =
        row.split('\t').collect::<Vec<_>>().try_into().unwrap();
    assert_eq!(ace, hash(r.read("guidelines/alpha/ace/approved.ace")));
    assert_eq!(
        coverage,
        hash("r1\tsource/evidence.txt\tp1\tFixture section\tace(approved)\n")
    );
    assert_eq!(payload, hash("Approved payload."));
    let mut selected = own.to_vec();
    selected.sort();
    assert_eq!(words, hash(selected.join("\n")), "{rows:?}");
    assert_eq!(
        review,
        hash(format!(
            "bundle v3 {doc}\nace {ace}\ncoverage {coverage}\npayload {payload}\nwords {words}\n"
        ))
    );
    review.to_owned()
}

#[test]
fn p6_frame_noun_with_another_preposition() {
    let r = Repo::site();
    r.write(
        "guidelines/alpha/ace/approved.ace",
        "A person waits for an interval.\n",
    );
    let ledger = r.read(LEDGER);
    let header = ledger.lines().next().unwrap();
    let template = ledger.lines().nth(1).unwrap();
    let decide = |digest: &str| {
        let mut row: Vec<_> = template.split('\t').collect();
        row[1] = digest;
        r.write(LEDGER, format!("{header}\n{}\n", row.join("\t")));
    };
    let stale = || {
        page(&r, "doc/approved").contains("No recorded decision applies to the version shown here.")
    };
    for kind in ["spacing", "window"] {
        let first = format!("{kind}\tat\tinterval");
        let next = format!("{kind}\tduring\tinterval");
        let absent = format!("{kind}\tfor\tvisit");
        let base = bundle(&r, &[&absent], &[]);
        decide(&base);
        assert!(!stale());
        let added = bundle(&r, &[&first, &absent], &[&first]);
        assert_ne!(base, added);
        assert!(stale());
        decide(&added);
        assert_eq!(added, bundle(&r, &[&first], &[&first]));
        assert!(!stale());
        let changed = bundle(&r, &[&next, &absent], &[&next]);
        assert_ne!(added, changed);
        assert!(stale());
        decide(&changed);
        assert!(!stale());
        assert_eq!(base, bundle(&r, &[&absent], &[]));
        assert!(stale());
    }
}

#[test]
fn p6_permuted_rows_keep_only_spelled_nouns() {
    let r = Repo::site();
    let mut rows = [
        "window\tduring\tinterval",
        "spacing\tat\tinterval",
        "spacing\tfor\tvisit",
        "window\tfor\tvisit",
    ];
    let own = [rows[0], rows[1]];
    r.write(
        "guidelines/alpha/ace/approved.ace",
        "Intervals exist. A person waits for a visit-time.\n",
    );
    let digest = bundle(&r, &rows, &own);
    prop::check(24, proptest::array::uniform4(0..4usize), |swaps| {
        let mut permuted = rows;
        for (i, j) in swaps.into_iter().enumerate() {
            permuted.swap(i, j);
        }
        assert_eq!(bundle(&r, &permuted, &own), digest);
        Ok(())
    });
    rows.reverse();
    assert_eq!(bundle(&r, &rows, &own), digest);
}

fn page(r: &Repo, file: &str) -> String {
    let response = r.get(&[
        "ui",
        "request",
        "GET",
        &format!("/g/alpha/{file}.html"),
        ".",
    ]);
    assert!(response.starts_with("HTTP 200\n"), "{file}: {response}");
    response
}

#[test]
fn p7_version_sentence_iff_linked() {
    let r = Repo::site();
    let ledger = r.read(LEDGER);
    let mut lines = ledger.lines();
    let header = lines.next().unwrap();
    let linked = lines.next().unwrap();
    let plain = lines.find(|s| s.starts_with("rejected\t")).unwrap();
    let sentence = "<p>A version that is a link opens the stored version of the text that the reviewer read.</p>";
    for (rows, count) in [
        (vec![], 0),
        (vec![plain], 0),
        (vec![linked], 1),
        (vec![linked, plain], 1),
    ] {
        let mut data = format!("{header}\n");
        for row in rows {
            data += row;
            data.push('\n');
        }
        r.write(LEDGER, data);
        let records = page(&r, "records");
        assert_eq!(records.matches("/commit/").count(), count);
        assert_eq!(records.matches(sentence).count(), count);
        assert!(!records.contains("Each version links to the stored version"));
        if count > 0 {
            assert!(records.contains(&format!("is not verified.</p>\n{sentence}\n<nav")));
        }
    }
}

#[test]
fn p7_main_and_record_main_are_distinct_targets() {
    let r = Repo::site();
    for ext in ["ace", "pl"] {
        let dir = r.0.join(G).join(ext);
        fs::rename(
            dir.join(format!("rejected.{ext}")),
            dir.join(format!("main.{ext}")),
        )
        .unwrap();
    }
    for file in ["coverage.tsv", "audit/projection-notes.tsv", "pl/main.pl"] {
        let path = format!("{G}/{file}");
        r.write(&path, r.read(&path).replace("rejected", "main"));
    }
    r.write("guidelines/alpha/vocabulary.tsv", "# format: kind\tlemma\tvalue\nsupersession\tmain\t20240229 https://example.org/r#absent A source\n");
    review::derive(&ckc(), &r.0.join(G));
    let mut ledger = r.read(LEDGER).replace("\nrejected\t", "\nmain\t");
    ledger = ledger.replace(
        "A second reviewer read the same version.",
        "id=\"main\" id=\"record-main\" href=\"#missing\"",
    );
    r.write(LEDGER, ledger);
    assert!(r.get(&["ui", "check", "."]).ends_with("ui: check ok\n"));
    assert!(page(&r, "doc/main").contains("href=\"https://example.org/r#absent\""));
    let records = page(&r, "records");
    assert!(records.contains("id=\"main\" id=\"record-main\" href=\"#missing\""));
    // The renderer is the only page source of ui check. Plant a missing and a doubled id
    // in the independent check of its output; the comment still spells both ids as text.
    let targets = |html: &str, id: &str| {
        let attr = format!("id=\"{id}\"");
        html.split('<')
            .skip(1)
            .filter_map(|t| t.split_once('>'))
            .filter(|(tag, _)| tag.split_ascii_whitespace().any(|a| a == attr))
            .count()
    };
    assert_eq!(targets(&records, "main"), 1);
    assert_eq!(targets(&records, "record-main"), 1);
    let section = "<section id=\"record-main\">";
    assert_eq!(
        targets(&records.replace(section, "<section>"), "record-main"),
        0
    );
    assert_eq!(
        targets(&records.replace(section, &section.repeat(2)), "record-main"),
        2
    );
    assert!(records.contains("href=\"#main\""));
    for doc in ["main", "contested", "stale", "approved"] {
        let link = format!("href=\"../records.html#record-{doc}\"");
        assert_eq!(
            page(&r, &format!("doc/{doc}")).matches(&link).count(),
            1,
            "{doc}"
        );
        let target = format!("<section id=\"record-{doc}\">");
        assert_eq!(records.matches(&target).count(), 1, "{doc}");
        assert!(records.contains(&format!("{target}\n<h2><a href=\"doc/{doc}.html\"")));
    }
    assert!(!page(&r, "doc/unreviewed").contains("records.html#"));
}

// Canonical Q18 seeds. Count bytes, not Unicode scalars. An incomplete code point starts at
// the last character boundary; an incomplete predicate has no following delimiter (q18 D3).
fn prefixes(text: &str, document: bool) {
    let r = Repo::empty();
    let mut failures = Vec::new();
    for end in 0..=text.len() {
        let bytes = &text.as_bytes()[..end];
        r.write("input", bytes);
        let out = r.command().args(["v1", "check", "input"]).output().unwrap();
        let p = &text[..text.floor_char_boundary(end)];
        let line = p.bytes().filter(|&b| b == b'\n').count() + 1;
        let col = p.rsplit('\n').next().unwrap().len() + 1;
        let full = end == text.len();
        let shorter = document && p.ends_with("guideline_event(actual,x,'é猫🦀').\n");
        let error = format!("ace_to_pl_error(check_load,noncanonical({line},{col})).\n");
        let ok = match out.status.code() {
            Some(0) => (full || shorter) && out.stderr.is_empty(),
            Some(2) => !full && out.stderr == error.as_bytes(),
            _ => false,
        };
        if !ok || !out.stdout.is_empty() {
            failures.push(format!(
                "byte {end}, expected ({line},{col}), full={full}: {out:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{}/{} prefixes or full file: {:?}",
        failures.len(),
        text.len() + 1,
        &failures[..failures.len().min(6)]
    );
}

#[test]
fn p9_document() {
    prefixes(
        &format!(
            "{}% S1: A structural clause.\nguideline_event(actual,x,'é猫🦀').\nguideline_event(actual,A,run) :- guideline_entity(actual,A,dog,countable), \\+ guideline_exclusion(no).\n",
            doc_header()
        ),
        true,
    );
}
#[test]
fn p9_delimited_predicate_keeps_arity_error_position() {
    let r = Repo::empty();
    let before = format!("{}% S1: A structural clause.\n", doc_header());
    r.write("input", format!("{before}guideline_event.\n"));
    let out = r.command().args(["v1", "check", "input"]).output().unwrap();
    let line = before.lines().count() + 1;
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert_eq!(
        out.stderr,
        format!("ace_to_pl_error(check_load,noncanonical({line},1)).\n").as_bytes()
    );
}
#[test]
fn p9_question() {
    prefixes(&seed("query-ulex-sha256-vocabulary-sha256"), false);
}
#[test]
fn p9_answers() {
    prefixes(&seed("answers").replace("sol([x])", "sol(['é猫'])"), false);
}
#[test]
fn p9_traces() {
    prefixes(&seed("traces"), false);
}

const LIMIT: usize = 1_048_576;

// In these compositions the only facts outside the supplied list are the two document records.
// The supplied facts have arity >= 4 and follow guideline_document/4 in standard order.
fn model(clauses: &str, facts: &[&str], bound: Option<&str>) {
    let r = Repo::empty();
    let header = doc_header();
    let mut list = header.lines().rev().take(2).collect::<Vec<_>>();
    list.reverse();
    assert!(list[0].starts_with("guideline_schema_version("));
    let mut expected = format!("{}\n{}\n", list[0], list[1]);
    for fact in facts {
        expected += fact;
        expected += ".\n";
    }
    r.write("doc", format!("{header}% S1: An instance.\n{clauses}"));
    r.write("manifest", "doc\tpayload\n");
    r.write("payload", "");
    r.write("list", &expected);
    let meter = format!("ace_to_pl model ok 1 documents {} facts\n", facts.len() + 2);
    for (args, success) in [
        (&["model-check", "manifest", "list"][..], &meter),
        (&["model", "manifest"][..], &expected),
    ] {
        let Output {
            status,
            stdout,
            stderr,
        } = r.command().arg("v1").args(args).output().unwrap();
        let err = String::from_utf8_lossy(&stderr);
        let label = format!(
            "{}: rc {status}, {} B out, {}",
            args[0],
            stdout.len(),
            err.chars().take(200).collect::<String>()
        );
        if let Some(kind) = bound {
            assert_eq!(status.code(), Some(3), "{label}");
            assert!(stdout.is_empty(), "{label}");
            assert!(
                err.starts_with(&format!(
                    "ace_to_pl_error(indeterminate,resource({kind})).\n"
                )),
                "{label}"
            );
        } else {
            assert!(status.success() && stderr.is_empty(), "{label}");
            assert!(stdout == success.as_bytes(), "{label}: wrong bytes");
        }
    }
}

// Fill a bare atom or the middle of a quoted one. The dot + LF never count.
fn width(left: &str, right: &str) {
    for n in [LIMIT, LIMIT + 1] {
        let fact = format!("{left}{}{right}", "a".repeat(n - left.len() - right.len()));
        assert_eq!(fact.len(), n);
        model(
            &format!("{fact}.\n"),
            &[&fact],
            (n > LIMIT).then_some("term_size"),
        );
    }
}

#[test]
fn p8_bare() {
    width("guideline_entity(actual,x,", ",countable)");
}
#[test]
fn p8_individual() {
    width("guideline_entity(actual,", ",word,countable)");
}
#[test]
fn p8_escaped() {
    width(r"guideline_entity(actual,x,'\'\'\\\n", "',countable)");
}
#[test]
fn p8_utf8() {
    width("guideline_entity(actual,x,'é猫🦀", "',countable)");
}
#[test]
fn p8_sign_and_digits() {
    let n = "9".repeat(512);
    width(
        "guideline_cardinality(actual,x,",
        &format!(",exactly,-{n})"),
    );
    let too_many = format!("guideline_cardinality(actual,x,na,exactly,-{n}9).\n");
    model(&too_many, &[], Some("number_size"));
}

#[test]
fn p8_nested_shared_dependencies() {
    // Two levels of derived identities. The last rule repeats one term under a negation-free
    // binder and a true NAF guard: one value in memory, two copies in the call's output.
    let entity = |x: &str, kind: &str| format!("guideline_entity(actual,{x},{kind},countable)");
    let inner = |x: &str| format!("'$guideline_id'(product,doc,1,ref(1),[{x}])");
    let outer = |x: &str| format!("'$guideline_id'(product,doc,1,ref(2),[{x},{x}])");
    let overhead = entity(&outer(&inner("")), "result").len();
    for n in [LIMIT, LIMIT + 1] {
        let free = n - overhead;
        let label = if free.is_multiple_of(2) {
            "result"
        } else {
            "results"
        };
        let a = "x".repeat(free / 2);
        let base = entity(&a, "seed");
        let first = entity(&inner(&a), "middle");
        let last = entity(&outer(&inner(&a)), label);
        assert_eq!(last.len(), n);
        let clauses = format!(
            "{base}.\n{} :- {}.\n{} :- {}, \\+ guideline_exclusion(never).\n",
            entity(&inner("A"), "middle"),
            entity("A", "seed"),
            entity(&outer("A"), label),
            entity("A", "middle")
        );
        model(
            &clauses,
            &[&base, &first, &last],
            (n > LIMIT).then_some("term_size"),
        );
    }
}

#[test]
fn p8_height_still_binds() {
    let mut clauses = String::from("guideline_entity(actual,x,k0,countable).\n");
    for i in 1..=1_001 {
        clauses += &format!(
            "guideline_entity(actual,'$guideline_id'(product,doc,1,ref({i}),[A]),k{i},countable) :- guideline_entity(actual,A,k{},countable).\n",
            i - 1
        );
    }
    model(&clauses, &[], Some("term_size"));
}

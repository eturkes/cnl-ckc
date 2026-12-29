// `ckc compendium merge | probe | apply` (contract cmp): a sweep's report merged into planted tables, one case
// a rule; access evidence through a fake `curl`; the committed tables replayed. CKC_COMPENDIUM_BIN selects
// a prebuilt executable.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const MD: &str = ".agent/compendium.md";
const TSV: &str = ".agent/compendium.tsv";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn program() -> PathBuf {
    std::env::var_os("CKC_COMPENDIUM_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")))
}

struct World(PathBuf);
impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
const ORGS: &[&str] = &[
    "Agency One|A1|federal|yes|https://a1.example/list|GIN; Medscape|2026-08-07 static-list; 4 index entries -> 2 eligible + 1 excluded",
    "Agency Two|A2|federal|yes|https://a2.example/list|PubMed PMID 1; DOI 10.1000/x|2026-08-07 pdf-index; 1 index entries -> 1 eligible + 0 excluded",
    "Society of Tests|ST|society|unverified|-|-|pending",
    "Closed Body|CB|other|no|-|excluded: no guidelines|-",
];
const ROWS: &[&str] = &[
    "Agency One|Alpha (2021)|https://a1.example/alpha|open|done|id=alpha",
    "Agency One|Beta (2020)|https://a1.example/beta|open|unqueued|-",
    "Agency Two|Gamma (2022)|https://a2.example/gamma|open|unqueued|-",
    "Society of Tests|Delta (2019)|https://st.example/delta|open|unqueued|off-index(found by the cross-check)",
    "Agency One|Old rules (2001)|https://a1.example/old|unverified|excluded(retired)|-",
];
impl World {
    // A git repository of its own: `probe` keeps its lock in the git directory.
    fn new(name: &str) -> Self {
        let dir = root().join(format!(
            "rust/target/compendium/{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(".agent")).unwrap();
        let world = Self(dir.canonicalize().unwrap());
        let git = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&world.0)
            .status();
        assert!(git.unwrap().success());
        world
    }
    fn planted(name: &str) -> Self {
        let world = Self::new(name);
        let table: String = ORGS
            .iter()
            .map(|o| format!("| {} |\n", o.replace('|', " | ")))
            .collect();
        let head = "| org | abbrev | class | CPGs | index URL | enum sources | swept |\n|---|---|---|---|---|---|---|\n";
        world.write(
            MD,
            &format!("# rules\n\n## Organizations\n\n{head}{table}\n## Guidelines\n\nrows\n"),
        );
        let rows: String = ROWS
            .iter()
            .map(|r| format!("{}\n", r.replace('|', "\t")))
            .collect();
        world.write(
            TSV,
            &format!("org\ttitle (year)\tURL\taccess\tstatus\tnotes\n{rows}"),
        );
        world
    }
    fn write(&self, path: &str, bytes: &str) {
        fs::write(self.0.join(path), bytes).unwrap();
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }
    fn tables(&self) -> [String; 2] {
        [self.read(MD), self.read(TSV)]
    }
    // Records separated by lines, their cells by `|`.
    fn report(&self, name: &str, records: &[&str]) {
        let text: String = records
            .iter()
            .map(|r| format!("{}\n", r.replace('|', "\t")))
            .collect();
        self.write(name, &text);
    }
    fn ckc(&self, args: &[&str]) -> Output {
        let bin = std::env::join_paths(
            std::iter::once(self.0.join("bin"))
                .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
        );
        Command::new(program())
            .arg("compendium")
            .args(args)
            .current_dir(&self.0)
            .env("PATH", bin.unwrap())
            .env("CKC_JOBS", "8")
            .output()
            .unwrap()
    }
    fn accepted(&self, args: &[&str]) -> String {
        let out = self.ckc(args);
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{text}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        text
    }
    // Both files keep their bytes + the answer names the reason.
    fn refused(&self, args: &[&str], why: &str) {
        let before = self.tables();
        let out = self.ckc(args);
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(1), "{why}: {text}");
        assert!(text.contains(why), "{why}: {text}");
        assert_eq!(self.tables(), before, "{why}");
    }
    fn row(&self, title: &str) -> Vec<String> {
        let tsv = self.read(TSV);
        let mut hits = tsv.lines().filter(|l| l.split('\t').nth(1) == Some(title));
        let row = hits
            .next()
            .unwrap_or_else(|| panic!("no row {title}:\n{tsv}"));
        assert!(hits.next().is_none(), "two rows {title}");
        row.split('\t').map(str::to_owned).collect()
    }
    fn swept(&self, org: &str) -> String {
        let md = self.read(MD);
        let row = md
            .lines()
            .find(|l| l.starts_with(&format!("| {org} |")))
            .unwrap();
        row.trim_end_matches(" |")
            .rsplit(" | ")
            .next()
            .unwrap()
            .to_owned()
    }
}
const SWEEP: &str = "org|Agency One|A1|federal|yes|https://a1.example/list|GIN; Medscape|2026-12-24 static-list; 5 index entries";
const TWO: &str = "org|Agency Two|A2|federal|yes|https://a2.example/list|PubMed PMID 1; DOI 10.1000/x|2026-12-24 pdf-index; 1 index entries";

#[test]
fn a_sweep_is_total_for_its_index() {
    let world = World::planted("total");
    // Alpha is in work: the report's cells for it are shown, never written. Beta left the index.
    world.report(
        "sweep.tsv",
        &[
            "# read on 2026-12-24",
            SWEEP,
            "row|Agency One|Alpha (2023)|https://a1.example/alpha|open|unqueued|-",
            "row|Agency One + Agency Two|Epsilon (2024)|https://a1.example/epsilon|unverified|provisional(access probe pending)|-",
            "row|Agency Two|Gamma (2022)|https://a2.example/gamma-2|open|unqueued|indexed-by=Agency One",
            "row|Agency One|Leaflet (2020)|https://a1.example/leaflet|unverified|excluded(patient education)|-",
        ],
    );
    let said = world.accepted(&["merge", "sweep.tsv"]);
    assert!(said.contains("kept the row of the queue, sweep.tsv differs: Alpha (2021)\n  title (year): Alpha (2021) -> Alpha (2023)"), "{said}");
    assert!(said.contains("replaced by sweep.tsv: Gamma (2022)\n  URL: https://a2.example/gamma -> https://a2.example/gamma-2"), "{said}");
    assert!(
        said.contains("1 organizations swept, 2 rows out, 2 rows in"),
        "{said}"
    );
    assert!(said.contains("ckc: compendium ok 4 organizations 5 rows; terminal remaining: orgs=1 rows=3 provisional=1"), "{said}");
    let titles: Vec<String> = world
        .read(TSV)
        .lines()
        .skip(1)
        .map(|l| l.split('\t').nth(1).unwrap().to_owned())
        .collect();
    assert_eq!(
        titles,
        [
            "Alpha (2021)",
            "Gamma (2022)",
            "Delta (2019)",
            "Leaflet (2020)",
            "Epsilon (2024)"
        ]
    );
    assert_eq!(
        world.swept("Agency One"),
        "2026-12-24 static-list; 5 index entries -> 2 eligible + 1 excluded"
    );
    assert_eq!(
        world.swept("Agency Two"),
        "2026-08-07 pdf-index; 1 index entries -> 2 eligible + 0 excluded"
    );
    // The same report again changes no byte.
    let once = world.tables();
    world.accepted(&["merge", "sweep.tsv"]);
    assert_eq!(world.tables(), once);
}

#[test]
fn two_reports_share_an_artifact() {
    let world = World::planted("shared");
    let joint = "row|Agency One + Agency Two|Joint (2025)|https://a1.example/joint|open|unqueued|-";
    world.report("one.tsv", &[SWEEP, joint]);
    world.report("two.tsv", &[TWO, joint]);
    world.accepted(&["merge", "one.tsv", "two.tsv"]);
    world.row("Joint (2025)");
    assert_eq!(
        world.swept("Agency Two"),
        "2026-12-24 pdf-index; 1 index entries -> 1 eligible + 0 excluded"
    );
    world.report("two.tsv", &[TWO, &joint.replace("open", "login(members)")]);
    world.refused(&["merge", "one.tsv", "two.tsv"], "one.tsv + two.tsv: two rows for one artifact: Joint (2025)\n  access: open -> login(members)");
}

#[test]
fn an_organization_enters_once() {
    let world = World::planted("new");
    let new = "new-org|Academy of Probes Foundation|AP|society|unverified|-|-|pending";
    world.report("new.tsv", &[new]);
    world.accepted(&["merge", "new.tsv"]);
    let once = world.tables();
    world.accepted(&["merge", "new.tsv"]);
    assert_eq!(world.tables(), once);
    for (record, why) in [
        (
            new.replace("pending", "blocked(gated)"),
            "the organization has another row already",
        ),
        (
            new.replace("Foundation", "Inc"),
            "one organization under two names: Academy of Probes Foundation || Academy of Probes Inc",
        ),
        (
            "org|Agency Three|A3|federal|unverified|-|-|pending".into(),
            "no such organization: Agency Three",
        ),
        (
            "new-org|Agency Three|A3|federal|yes|-|PubMed PMID 1; NCBI Bookshelf NBK2|pending"
                .into(),
            "CPGs=yes needs two independent sources, holds 1: Agency Three",
        ),
        (
            "new-org|Agency Three|A3|federal|yes|-|PubMed; GIN|pending".into(),
            "PubMed source without an identifier: Agency Three",
        ),
        (
            "new-org|APTA Probes|AP|society|yes|-|APTA sections/academies; GIN|pending".into(),
            "holds 1: APTA Probes",
        ),
        (
            "new-org|Agency Three|A3|federal|unverified|-|My list|pending".into(),
            "no known owner for source `My list`",
        ),
        (
            "new-org|Agency Three|A3|federal|no|-|-|-".into(),
            "CPGs=no needs `excluded: <reason>`: Agency Three",
        ),
        (
            SWEEP.replace("; 5 index entries", ""),
            "a dated sweep without `; <n> index entries`: Agency One",
        ),
        (
            SWEEP.replace("; 5 index", "; unknown index"),
            "a dated sweep without `; <n> index entries`: Agency One",
        ),
        ("org|Agency One|A1".into(), "report.tsv:1: not a record"),
    ] {
        world.report("report.tsv", &[&record]);
        world.refused(&["merge", "report.tsv"], why);
    }
}

#[test]
fn a_row_needs_its_own_sweep() {
    let world = World::planted("standing");
    for (records, why) in [
        (
            vec!["row|Agency One|Zeta (2024)|https://a1.example/zeta|open|unqueued|-"],
            "no sweep of this merge carries the row: Zeta (2024) (Agency One)",
        ),
        (
            vec![
                SWEEP,
                "row|Agency Two|Zeta (2024)|https://a1.example/zeta|open|unqueued|-",
            ],
            "no sweep of this merge carries the row",
        ),
        // Agency One's index lists Agency Two's artifact under Agency One's name.
        (
            vec![
                SWEEP,
                "row|Agency One|Gamma (2022)|https://a2.example/gamma|open|unqueued|-",
            ],
            "another organization's row stands for the artifact: Gamma (2022)\n  org: Agency Two -> Agency One",
        ),
        // Alpha's title at Beta's address: replacing Beta would leave Alpha to meet the report again.
        (
            vec![
                TWO,
                "row|Agency One|Alpha (2021)|https://a1.example/beta|open|unqueued|indexed-by=Agency Two",
            ],
            "one row for several kept rows: Alpha (2021) (https://a1.example/beta)\n  Agency One | Alpha (2021) | https://a1.example/alpha\n  Agency One | Beta (2020) | https://a1.example/beta",
        ),
        (
            vec![
                SWEEP,
                "row|Agency One|Zeta|https://a1.example/zeta|open|unqueued|-",
            ],
            "title lacks terminal (year): Zeta",
        ),
        (
            vec![SWEEP, SWEEP],
            "the organization has a record in report.tsv too: Agency One",
        ),
    ] {
        world.report("report.tsv", &records);
        world.refused(&["merge", "report.tsv"], why);
    }
    // An off-index row stays through a sweep of its own issuer, which counts it.
    let sweep = "org|Society of Tests|ST|society|unverified|-|-|2026-08-07 a; 0 index entries";
    world.report("report.tsv", &[sweep]);
    world.accepted(&["merge", "report.tsv"]);
    assert_eq!(world.row("Delta (2019)")[0], "Society of Tests");
    assert!(
        world
            .swept("Society of Tests")
            .ends_with("-> 1 eligible + 0 excluded")
    );
    // It stays until a report carries its artifact; the third index then names every issuer.
    world.report("report.tsv", &[SWEEP, "row|Society of Tests + Agency Two|Delta (2019)|https://st.example/delta|open|unqueued|indexed-by=Agency One"]);
    world.accepted(&["merge", "report.tsv"]);
    assert_eq!(
        world.row("Delta (2019)")[0],
        "Society of Tests + Agency Two"
    );
    // One of the two indexes that carry a row can correct its issuers.
    for (issuer, by) in [
        ("Society of Tests", "Agency One + Agency Two"),
        ("Agency Two", "Agency One"),
    ] {
        let row = format!(
            "row|{issuer}|Delta (2019)|https://st.example/delta|open|unqueued|indexed-by={by}"
        );
        world.report("report.tsv", &[SWEEP, &row]);
        world.accepted(&["merge", "report.tsv"]);
        assert_eq!(world.row("Delta (2019)")[0], issuer);
    }
    for args in [&["fetch", "a"][..], &["fetch", "a", "b"], &["merge"], &[]] {
        assert_eq!(world.ckc(args).status.code(), Some(2), "{args:?}");
    }
}

// Every sweep of the committed tables, replayed from its own rows, changes no byte.
#[test]
fn the_committed_tables_replay() {
    let world = World::new("committed");
    for path in [MD, TSV] {
        world.write(path, &fs::read_to_string(root().join(path)).unwrap());
    }
    let before = world.tables();
    let md = world.read(MD);
    let orgs = md.split_once("\n## Organizations\n").unwrap().1;
    let mut report = String::new();
    let mut swept = vec![];
    for line in orgs.lines().filter(|l| l.contains(" index entries -> ")) {
        let cells: Vec<&str> = line.trim_matches(['|', ' ']).split(" | ").collect();
        swept.push(cells[0]);
        report.push_str(&format!("org\t{}\n", cells.join("\t")));
    }
    assert!(swept.len() > 20, "{}", swept.len());
    let mut rows = 0;
    for line in world.read(TSV).lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let from = match cells[5].split_once("indexed-by=") {
            Some((_, marked)) => marked.split(';').next().unwrap(),
            None => cells[0],
        };
        if from.split(" + ").any(|o| swept.contains(&o)) {
            rows += 1;
            report.push_str(&format!("row\t{line}\n"));
        }
    }
    assert!(rows > 500, "{rows}");
    world.write("report.tsv", &report);
    let said = world.accepted(&["merge", "report.tsv"]);
    assert!(
        !said.contains("replaced") && !said.contains("kept"),
        "{said}"
    );
    assert!(world.tables() == before);
}

// The fake `curl`: the answer of the URL's last word, each call's start + end in a log.
const CURL: &str = r#"#!/bin/sh
for url; do :; done
name=${url##*/}
echo "start $(date +%s%N) $url" >> "$PWD/log"
sleep 0.2
say() { printf '%s' "$2"; printf '\n%s\ttext/html\t%s' "$1" "${3:-$url}" >&2; }
case "$url" in
https://r.jina.ai/*walled) say 200 "$(head -c 900 /dev/zero | tr '\0' t)" ;;
https://r.jina.ai/*) say 200 "Warning: Target URL returned error 403" ;;
*)
    case "$name" in
    alpha | delta | long) say 200 "Recommendation 1" ;;
    beta) say 404 "gone" ;;
    walled) say 403 "<title>Just a moment...</title>" ;;
    gated) say 200 "Sign in to view the full text" ;;
    cookie) say 200 "<p>page" "https://a1.example/action/cookieAbsent" ;;
    flaky) n=$(grep -c '^start.*flaky' "$PWD/log"); if [ "$n" -lt 3 ]; then say 503 busy; else say 200 text; fi ;;
    cut) printf '<ht'; printf '\n200\ttext/html\t%s' "$url" >&2; echo "end $(date +%s%N) $url" >> "$PWD/log"; exit 28 ;;
    down) echo "curl: (28) timed out" >&2; printf '\n000\t\t%s' "$url" >&2; echo "end $(date +%s%N) $url" >> "$PWD/log"; exit 28 ;;
    esac ;;
esac
echo "end $(date +%s%N) $url" >> "$PWD/log"
"#;

#[test]
fn evidence_moves_the_access_of_a_row() {
    let world = World::planted("probe");
    fs::create_dir(world.0.join("bin")).unwrap();
    world.write("bin/curl", CURL);
    fs::set_permissions(world.0.join("bin/curl"), fs::Permissions::from_mode(0o755)).unwrap();
    let pending = "unverified|provisional(access probe pending)|-";
    let names = ["alpha", "walled", "gated", "cookie", "flaky"];
    let mut records: Vec<String> = names
        .iter()
        .map(|n| format!("row|Agency One|{n} (2024)|https://a1.example/{n}|{pending}"))
        .collect();
    records.push(format!(
        "row|Agency Two|down (2024)|https://a2.example/down|{pending}"
    ));
    records.push(format!(
        "row|Agency Two|cut (2024)|https://a3.example/cut|{pending}"
    ));
    records.push(
        "row|Agency Two|out (2024)|https://a2.example/out|unverified|excluded(retired)|-".into(),
    );
    records.push("row|Agency Two|year (2024)|https://a2.example/long|unverified|provisional(year unresolved)|-".into());
    records.insert(0, "# kept".into());
    world.report(
        "report.tsv",
        &records.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    let said = world.accepted(&["probe", "evidence.tsv", "report.tsv"]);
    assert!(
        said.contains("ckc: probe ok 8 urls: challenge=1 error=2 gated=1 open=4"),
        "{said}"
    );
    let unread: Vec<&str> = said.lines().filter(|l| !l.contains("probe ok")).collect();
    assert_eq!(
        unread,
        [
            "ckc: probe: open(reader) https://a1.example/walled",
            "ckc: probe: gated(sign in to view) https://a1.example/gated",
            "ckc: probe: challenge(cookie page) https://a1.example/cookie",
            "ckc: probe: error(28) https://a2.example/down",
            "ckc: probe: error(28) https://a3.example/cut",
        ]
    );
    // Each cell = the fake `curl`'s answer: status, type, the length of its body, where it ended.
    let evidence = world.read("evidence.tsv");
    let mut want = "url\tverdict\thttp\ttype\tbytes\tfinal\n".to_owned();
    for (url, verdict, http, kind, bytes, last) in [
        ("a1.example/alpha", "open", "200", "text/html", 16, ""),
        (
            "a1.example/walled",
            "open(reader)",
            "403",
            "text/html",
            31,
            "",
        ),
        (
            "a1.example/gated",
            "gated(sign in to view)",
            "200",
            "text/html",
            29,
            "",
        ),
        (
            "a1.example/cookie",
            "challenge(cookie page)",
            "200",
            "text/html",
            7,
            "a1.example/action/cookieAbsent",
        ),
        ("a1.example/flaky", "open", "200", "text/html", 4, ""),
        ("a2.example/down", "error(28)", "-", "-", 0, ""),
        // Status 200, then a body that broke off.
        ("a3.example/cut", "error(28)", "-", "text/html", 3, ""),
        ("a2.example/long", "open", "200", "text/html", 16, ""),
    ] {
        let last = if last.is_empty() { url } else { last };
        want += &format!("https://{url}\t{verdict}\t{http}\t{kind}\t{bytes}\thttps://{last}\n");
    }
    assert_eq!(evidence, want);
    // One request a host at a time, 1.5 s apart; two hosts side by side.
    let log = world.read("log");
    let mut spans: Vec<(&str, u64, u64)> = vec![];
    for line in log.lines() {
        let mut words = line.split(' ');
        let (what, at, url) = (
            words.next().unwrap(),
            words.next().unwrap(),
            words.next().unwrap(),
        );
        let (at, host) = (at.parse().unwrap(), url.split('/').nth(2).unwrap());
        match what {
            "start" => spans.push((host, at, 0)),
            _ => {
                spans
                    .iter_mut()
                    .find(|s| s.0 == host && s.2 == 0)
                    .unwrap()
                    .2 = at
            }
        }
    }
    let of = |host: &str| {
        spans
            .iter()
            .filter(|s| s.0 == host)
            .copied()
            .collect::<Vec<_>>()
    };
    let (one, two) = (of("a1.example"), of("a2.example"));
    assert_eq!((one.len(), two.len()), (7, 4), "{log}");
    for calls in [&one, &two, &of("r.jina.ai")] {
        for pair in calls.windows(2) {
            assert!(pair[1].1 >= pair[0].2 + 1_500_000_000, "{log}");
        }
    }
    assert!(one[0].1 < two[0].2 && two[0].1 < one[0].2, "{log}");
    world.accepted(&["apply", "evidence.tsv", "report.tsv"]);
    let report = world.read("report.tsv");
    assert!(report.starts_with("# kept\n"), "{report}");
    let row = |name: &str| {
        let line = report
            .lines()
            .find(|l| l.contains(&format!("\t{name} (2024)\t")))
            .unwrap();
        line.split('\t')
            .skip(4)
            .take(2)
            .collect::<Vec<_>>()
            .join("|")
    };
    for (name, want) in [
        ("alpha", "open|unqueued"),
        ("walled", "open|unqueued"),
        ("flaky", "open|unqueued"),
        (
            "gated",
            "unverified|provisional(access unverified: gated(sign in to view))",
        ),
        (
            "cookie",
            "unverified|provisional(access unverified: challenge(cookie page))",
        ),
        (
            "down",
            "unverified|provisional(access unverified: error(28))",
        ),
        (
            "cut",
            "unverified|provisional(access unverified: error(28))",
        ),
        ("out", "unverified|excluded(retired)"),
        ("year", "unverified|provisional(year unresolved)"),
    ] {
        assert_eq!(row(name), want);
    }
    // A person names the gate: the evidence says so again, + changes nothing more.
    assert_eq!(
        world.accepted(&["apply", "evidence.tsv", "report.tsv"]),
        "ckc: compendium: a person names the gate, gated(sign in to view): https://a1.example/gated\n"
    );
    assert_eq!(world.read("report.tsv"), report);
    // The table's own rows, one organization's: Beta is gone, Alpha is in work.
    let said = world.accepted(&["probe", "evidence.tsv", "Agency One"]);
    assert!(said.contains("probe ok 2 urls: http=1 open=1"), "{said}");
    world.accepted(&["apply", "evidence.tsv"]);
    assert_eq!(
        world.row("Beta (2020)")[3..5],
        ["unverified", "provisional(access unverified: http(404))"]
    );
    assert_eq!(world.row("Alpha (2021)")[4], "done");
    let once = world.tables();
    world.accepted(&["apply", "evidence.tsv"]);
    assert_eq!(world.tables(), once);
    world.refused(
        &["probe", "evidence.tsv", "Agency Nine"],
        "no such organization: Agency Nine",
    );
}

use super::base64;
use super::oracle::{CSS, NARROW, PRINT_CSS};
use super::pdl_forms::{POSTED, posted};
use super::{dq10, frm, ldg, pdl, rev_k, vbd_port};
use super::support::*;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

const OLD_CSP: &str = "ceqWjP6N4e7DIvYMclbfnBzryu3YAwfoDBRiNcC8+hw=";
// Later recorded migration: SEC5 (security review F1) appends three CSP
// directives; the replay runs its script after the D10 one.
const SEC5_CSP: &str = "; base-uri 'none'; form-action 'self'; frame-ancestors 'none'";
// SEC7 adds `--session` to the `ckc ui` usage line after D10.
const SEC7_USAGE: [&str; 2] = [
    "[--token <text>] [--now <utc-iso>]",
    "[--token <text>] [--session <64 hex>] [--now <utc-iso>]",
];
// RD (contract rd D1/D4) puts the publication sentence between the decision choices and the
// reviewer name of every form; the replay runs its script after SEC7.
const RD_ANCHOR: &str = "</fieldset>\n<label for=\"reviewer\">Reviewer name</label>\n";
const RD_NOTE: &str = "<p>Your name and comment are published with your decision in the knowledge base and its public repository.</p>\n";
// REV-K (contract rev-k P1/P2) re-colors four stylesheet rules + puts each count noun in its
// number; the replay runs its script after RD.
const REV_K: &str = ".agent/archive/migrations/rev-k-repin.py";
// DQ10 adds the superseded-notice wrap rule to the stylesheet; the replay runs its script after REV-K.
const DQ10: &str = ".agent/archive/migrations/dq10-repin.py";
// PDL makes a form's ledger digest its document's own; the replay runs its script after DQ10.
const PDL: &str = ".agent/archive/migrations/pdl-repin.py";
// FRM re-pins the referrer policy header; its script runs after PDL.
const FRM: &str = ".agent/archive/migrations/frm-repin.py";
// LDG re-pins the pages of a refused name or comment; its script runs after FRM.
const LDG: &str = ".agent/archive/migrations/ldg-repin.py";
const PRINT_END: &str =
    ".chip { border: 1px solid #111827; background: none; color: inherit; }\n}\n</style>";
// Cases added after the pre-unit archive (DQ10: the spaceless supersession citation; dsp: a C1 control).
// They have no legacy form, so P7 leaves them out; their goldens are ui_fixtures' byte pins.
const POST_UNIT: [&str; 2] = [
    "green/superseded-spaceless-citation",
    "red/unsupported-control-c1-readme",
];

fn baseline() -> Scratch {
    let scratch = Scratch::new("pre-unit");
    let archive = root().join("tests/ur-ui/pre-unit-ui.tar.gz");
    assert_eq!(
        sha(fs::read(&archive).unwrap()),
        BASE_ARCHIVE_SHA,
        "immutable b000bb33 fixture bytes"
    );
    let out = command(
        Path::new("tar"),
        &scratch.0,
        &[
            "-xzf",
            archive.to_str().unwrap(),
            "-C",
            scratch.0.to_str().unwrap(),
        ],
    );
    ok(&out, "pre-unit fixture extraction");
    // Keep the archive frozen; port its document + rendered-code blocks at run time.
    let anchor = ":- discontiguous(guideline_exclusion/1).\n";
    let pairs = ":- multifile(guideline_supersession/4).\n:- discontiguous(guideline_supersession/4).\n:- multifile(guideline_evaluation_date/1).\n:- discontiguous(guideline_evaluation_date/1).\n:- multifile(guideline_judgment/3).\n:- discontiguous(guideline_judgment/3).\n";
    let ui = scratch.0.join("tests/ui");
    let mut carriers = 0;
    let mut pages = 0;
    for (path, bytes) in files(&ui) {
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        if text.contains(anchor) {
            assert_eq!(text.matches(anchor).count(), 1, "{}", path.display());
            let mut ported = text.replacen(anchor, &format!("{anchor}{pairs}"), 1);
            let summary = "<summary>Compiled Prolog (";
            if let Some((_, tail)) = text.split_once(summary) {
                assert_eq!(text.matches(summary).count(), 1);
                let lines = tail.split_once(" lines)</summary>").unwrap().0;
                let count: usize = lines.parse().unwrap();
                ported = ported.replacen(
                    &format!("{summary}{lines} lines)</summary>"),
                    &format!(
                        "{summary}{} lines)</summary>",
                        count + pairs.lines().count()
                    ),
                    1,
                );
                pages += 1;
            }
            write(&ui.join(path), ported);
            carriers += 1;
        }
    }
    assert_eq!(carriers, 26, "frozen document + rendered-code block census");
    assert_eq!(pages, 12, "frozen compiled-code line-count census");
    vbd_port::port(&root(), &scratch.0);
    scratch
}

fn lines(path: &Path) -> Vec<String> {
    if !path.is_file() {
        return Vec::new();
    }
    read(path)
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn current_script() -> String {
    let scratch = Scratch::new("script");
    let tree = scratch.0.join("tree");
    copy_tree(&root().join("tests/ui/green/highlight/tree"), &tree, false);
    let outdir = scratch.0.join("pages");
    ok(
        &native(
            &scratch.0,
            &[
                "ui",
                "render",
                outdir.to_str().unwrap(),
                tree.to_str().unwrap(),
            ],
        ),
        "fixed script carrier",
    );
    script(&read(&outdir.join("g/hl/doc/h-1.html")))
        .expect("highlight script")
        .to_owned()
}

fn page_file(path: &Path, bytes: &[u8]) -> bool {
    let relative = path.to_string_lossy();
    if relative.contains("/tree/") || relative.contains("/worktree/") {
        return false;
    }
    let Ok(value) = std::str::from_utf8(bytes) else {
        return false;
    };
    value.starts_with("<!doctype html>")
        || (value.starts_with("HTTP ")
            && value
                .split_once("\n\n")
                .is_some_and(|(_, body)| body.starts_with("<!doctype html>")))
}

fn removal_allowed(path: &str, heading: &str) -> bool {
    let timing_cases = [
        "timing",
        "q12-timing",
        "q13-timing",
        "temporal-words",
        "q12-temporal-words",
        "q13-temporal-words",
    ];
    if heading == "Timing as compiled" {
        timing_cases.iter().any(|name| {
            path == format!("green/{name}/golden/g/alpha/doc/h.html")
                || path == format!("green/{name}/golden/g/alpha/doc/t.html")
        })
    } else {
        ["temporal-words", "q12-temporal-words", "q13-temporal-words"]
            .iter()
            .any(|name| path == format!("green/{name}/golden/g/alpha/index.html"))
    }
}

fn repin_csp(value: &str, new_script: &str) -> String {
    if !value.starts_with("HTTP ") {
        return value.to_owned();
    }
    let (head, body) = value
        .split_once("\n\n")
        .expect("baseline response boundary");
    let anchor = format!("'sha256-{OLD_CSP}'");
    assert!(head.contains(&anchor), "baseline response CSP anchor");
    let hash = base64(&Sha256::digest(new_script.as_bytes()));
    format!(
        "{}\n\n{body}",
        head.replacen(&anchor, &format!("'sha256-{hash}'{SEC5_CSP}"), 1)
    )
}

fn remove_sections(label: &str, text: &mut String) -> String {
    let mut removed = String::new();
    for (level, heading) in [("h3", "Timing as compiled"), ("h2", "Time words")] {
        let start = format!("<section>\n<{level}>{heading}</{level}>\n");
        if let Some(at) = text.find(&start) {
            assert!(
                removal_allowed(label, heading),
                "D10 unexpected {heading} at {label}"
            );
            let end =
                at + text[at..].find("</section>\n").expect("section end") + "</section>\n".len();
            removed += &text[at..end];
            text.replace_range(at..end, "");
        }
    }
    removed
}

fn transformed(path: &Path, bytes: &[u8], new_script: &str) -> Vec<u8> {
    if !page_file(path, bytes) {
        let relative = path.to_string_lossy();
        if !relative.contains("/tree/")
            && !relative.contains("/worktree/")
            && let Ok(value) = std::str::from_utf8(bytes)
        {
            return repin_csp(value, new_script)
                .replace(SEC7_USAGE[0], SEC7_USAGE[1])
                .into_bytes();
        }
        return bytes.to_vec();
    }
    let mut text = std::str::from_utf8(bytes).unwrap().to_owned();
    let label = path.to_str().unwrap();
    assert_eq!(
        text.matches(NARROW).count(),
        1,
        "{label}: baseline narrow-rule anchor"
    );
    text = text.replacen(NARROW, &format!("{CSS}{NARROW}"), 1);
    assert_eq!(
        text.matches(PRINT_END).count(),
        1,
        "{label}: baseline print-end anchor"
    );
    text = text.replacen(
        PRINT_END,
        &PRINT_END.replace("\n}\n</style>", &format!("\n{PRINT_CSS}}}\n</style>")),
        1,
    );
    if let Some(old_script) = script(&text).map(str::to_owned) {
        text = text.replacen(
            &format!("<script>{old_script}</script>"),
            &format!("<script>{new_script}</script>"),
            1,
        );
    }
    remove_sections(label, &mut text);
    assert!(
        text.matches(RD_ANCHOR).count() <= 1,
        "{label}: baseline form anchor"
    );
    text = text.replacen(
        RD_ANCHOR,
        &RD_ANCHOR.replacen("</fieldset>\n", &format!("</fieldset>\n{RD_NOTE}"), 1),
        1,
    );
    repin_csp(&dq10::map(&rev_k::map(&text, true), true), new_script).into_bytes()
}

struct LegacyFixture {
    scratch: Scratch,
    case: PathBuf,
    tree: PathBuf,
    tree_arg: String,
}
impl LegacyFixture {
    fn new(case: &Path, label: &Path) -> Self {
        let scratch = Scratch::new("legacy-case");
        let material = ["tree-order.txt", "empty-dirs.txt", "worktree"]
            .iter()
            .any(|p| case.join(p).exists());
        let relative = Path::new("tests/ui").join(label).join("tree");
        let tree = scratch.0.join(if material {
            PathBuf::from("materialized/tree")
        } else {
            relative.clone()
        });
        fs::create_dir_all(&tree).unwrap();
        let input = files(&case.join("tree"));
        let order = if case.join("tree-order.txt").is_file() {
            lines(&case.join("tree-order.txt"))
                .into_iter()
                .map(PathBuf::from)
                .collect()
        } else {
            input.keys().cloned().collect::<Vec<_>>()
        };
        let mut sorted = order.clone();
        sorted.sort();
        assert_eq!(
            sorted,
            input.keys().cloned().collect::<Vec<_>>(),
            "legacy tree inventory"
        );
        for path in order {
            write(&tree.join(&path), &input[&path]);
        }
        for path in lines(&case.join("empty-dirs.txt")) {
            fs::create_dir_all(tree.join(path)).unwrap();
        }
        if case.join("worktree").is_dir() {
            for args in [
                vec!["init", "-q", "-b", "main"],
                vec!["add", "-A"],
                vec!["commit", "-q", "-m", "fixture corpus"],
            ] {
                ok(
                    &command(Path::new("git"), &tree, &args),
                    "legacy fixture git",
                );
            }
            copy_tree(&case.join("worktree"), &tree, false);
        }
        let tree_arg = if material {
            tree.to_str().unwrap().into()
        } else {
            relative.to_str().unwrap().into()
        };
        Self {
            scratch,
            case: case.to_owned(),
            tree,
            tree_arg,
        }
    }
}

#[test]
fn p7_every_legacy_render_and_http_body_changes_only_at_d10_sites() {
    let base = baseline();
    let ui = base.0.join("tests/ui");
    let new_script = current_script();
    let mut c = Checks::default();
    let mut rendered = 0;
    let mut requested = 0;
    for color in ["green", "red"] {
        let mut cases: Vec<_> = fs::read_dir(ui.join(color))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        cases.sort();
        for case in cases {
            let label = case.strip_prefix(&ui).unwrap();
            if color == "green" && case.join("golden").is_dir() {
                let fx = LegacyFixture::new(&case, label);
                let outdir = fx.scratch.0.join("pages");
                let out = native(
                    &fx.scratch.0,
                    &[
                        "ui",
                        "render",
                        outdir.to_str().unwrap(),
                        fx.tree.to_str().unwrap(),
                    ],
                );
                ok(&out, "P7 legacy render");
                let output = files(&outdir);
                let golden = files(&case.join("golden"));
                assert_eq!(
                    output.keys().collect::<Vec<_>>(),
                    golden.keys().collect::<Vec<_>>(),
                    "P7 legacy render inventory"
                );
                for (path, expected) in golden {
                    let rel = label.join("golden").join(&path);
                    let want = transformed(&rel, &expected, &new_script);
                    let want = std::str::from_utf8(&want).unwrap();
                    c.equal(
                        std::str::from_utf8(&output[&path]).unwrap(),
                        &pdl::map(want, true, &fx.tree, path.to_str().unwrap()),
                        &format!("P7 render {}", rel.display()),
                    );
                    if page_file(&rel, &expected) {
                        rendered += 1;
                    }
                }
            }
            let request_rows = lines(&case.join("case.tsv"));
            if !request_rows.iter().any(|l| l.starts_with("request ")) {
                continue;
            }
            let fx = LegacyFixture::new(&case, label);
            for (i, row) in request_rows.iter().enumerate() {
                let f: Vec<_> = row.split('\t').collect();
                assert_eq!(f.len(), 4);
                if !f[0].starts_with("request ") {
                    continue;
                }
                let mut args = vec!["ui".to_owned()];
                let route = f[0].split(' ').nth(2).unwrap_or_default();
                args.extend(f[0].split(' ').map(|arg| {
                    if arg == "@TREE@" {
                        fx.tree_arg.clone()
                    } else {
                        posted(arg, &fx.tree, route)
                    }
                }));
                let argv: Vec<_> = args.iter().map(String::as_str).collect();
                let out = native(&fx.scratch.0, &argv);
                c.require(
                    out.status.code() == Some(f[1].parse::<i32>().unwrap()),
                    format!("P7 {} request[{i}] rc", label.display()),
                );
                if f[3] == "-" {
                    c.require(out.stdout.is_empty(), "P7 empty HTTP output");
                    continue;
                }
                let bytes = fs::read(fx.case.join(ldg::twin(f[3]))).unwrap();
                let rel = label.join(f[3]);
                if !bytes.starts_with(b"HTTP ") {
                    continue;
                }
                let want = transformed(&rel, &bytes, &new_script);
                let want = std::str::from_utf8(&want).unwrap();
                c.equal(
                    std::str::from_utf8(&out.stdout).unwrap(),
                    &ldg::map(&frm::map(&pdl::map(want, true, &fx.tree, route), true), true),
                    &format!("P7 HTTP {}", rel.display()),
                );
                requested += 1;
            }
        }
    }
    assert!(
        rendered >= 100 && requested >= 20,
        "P7 complete positive census: {rendered} pages, {requested} HTTP responses"
    );
    eprintln!("UR P7 census: {rendered} rendered pages; {requested} complete HTTP responses");
    c.finish("P7 legacy bytes");
}

fn retired_assertion(path: &Path, line: &str, before: &Files) -> bool {
    let fields: Vec<_> = line.trim_end_matches('\n').split('\t').collect();
    if fields.len() != 3 || fields[1] != "contains" {
        return false;
    }
    let target = path.parent().unwrap().join("golden").join(fields[0]);
    let mut remaining = String::from_utf8(before[&target].clone()).unwrap();
    let removed = remove_sections(target.to_str().unwrap(), &mut remaining);
    if removed.is_empty() {
        return false;
    }
    assert_eq!(fields[2].len() % 2, 0, "baseline assertion hex pairs");
    let needle: Vec<_> = fields[2]
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    let needle = String::from_utf8(needle).unwrap();
    if !removed.contains(&needle) {
        return false;
    }
    assert!(
        !needle.is_empty() && !remaining.contains(&needle),
        "assertion also pins retained bytes: {} {line}",
        path.display()
    );
    true
}

// A pre-pdl fixture page, response or request row for the document of `route` → the committed one (FRM's
// header line included):
// a digest of one of the case's `ledgers` names the document's rows in it.
fn repin(text: &str, ledgers: &[&[u8]], route: &str) -> String {
    let id = route.rsplit('/').next().unwrap().split('.').next().unwrap();
    let mut out = ldg::map(&frm::map(&text.replace(pdl::OLD, pdl::NEW), true), true);
    for mark in [POSTED, pdl::FIELD] {
        if let Some((head, tail)) = out.split_once(mark)
            && let Some(ledger) = ledgers.iter().find(|l| tail.starts_with(&pdl::hex(l)))
        {
            out = format!("{head}{mark}{}{}", pdl::own(ledger, id), &tail[64..]);
        }
    }
    out
}

// The PDL generation of a fixture file: request rows + pages alone, fixture inputs stay.
fn pdl_repinned(path: &Path, bytes: Vec<u8>, before: &Files) -> Vec<u8> {
    let parts: Vec<_> = path.iter().map(|p| p.to_str().unwrap()).collect();
    let case: PathBuf = path.iter().take(2).collect();
    if parts.len() < 3 || ["tree", "worktree", "after"].contains(&parts[2]) {
        return bytes;
    }
    let Ok(text) = String::from_utf8(bytes.clone()) else {
        return bytes;
    };
    let ledgers: Vec<&[u8]> = before
        .iter()
        .filter(|(p, _)| p.starts_with(&case) && p.ends_with("adjudication.tsv"))
        .map(|(_, bytes)| bytes.as_slice())
        .collect();
    let route = |row: &str| row.split(' ').nth(2).unwrap_or_default().to_owned();
    if parts[2] == "case.tsv" {
        let rows = text.split_inclusive('\n');
        return rows
            .map(|row| repin(row, &ledgers, &route(row)))
            .collect::<String>()
            .into_bytes();
    }
    let rows = String::from_utf8(before[&case.join("case.tsv")].clone()).unwrap();
    let asked = rows
        .lines()
        .find(|row| row.split('\t').nth(3) == Some(parts[2]))
        .map(route);
    repin(&text, &ledgers, &asked.unwrap_or_else(|| parts.join("/"))).into_bytes()
}

fn compare_migration(
    actual: &Files,
    before: &Files,
    new_script: &str,
    label: &str,
    c: &mut Checks,
) {
    for (path, bytes) in before {
        if path.file_name().is_some_and(|s| s == "assertions.tsv") {
            let kept = std::str::from_utf8(bytes)
                .unwrap()
                .split_inclusive('\n')
                .filter(|line| !retired_assertion(path, line, before))
                .collect::<String>();
            let got = actual
                .get(path)
                .map(|b| std::str::from_utf8(b).unwrap())
                .unwrap_or("");
            c.require(
                actual.contains_key(path) && got == kept,
                format!(
                    "{label} {}: only D10 section-presence rows may leave",
                    path.display()
                ),
            );
        } else {
            let bytes = path
                .file_name()
                .and_then(|name| before.get(&path.with_file_name(ldg::twin(name.to_str()?))))
                .unwrap_or(bytes);
            let expected = pdl_repinned(path, transformed(path, bytes, new_script), before);
            c.require(
                actual.get(path).is_some_and(|b| *b == expected),
                format!("{label} {}: byte delta outside D10", path.display()),
            );
        }
    }
    for path in actual.keys() {
        c.require(
            before.contains_key(path),
            format!("{label} unexpected file {}", path.display()),
        );
    }
}

#[test]
fn p7_golden_migration_is_complete_bounded_and_idempotent() {
    let base = baseline();
    let ui = base.0.join("tests/ui");
    let before = files(&ui);
    let retired: usize = before
        .iter()
        .filter(|(path, _)| path.file_name().is_some_and(|s| s == "assertions.tsv"))
        .map(|(path, bytes)| {
            std::str::from_utf8(bytes)
                .unwrap()
                .split_inclusive('\n')
                .filter(|line| retired_assertion(path, line, &before))
                .count()
        })
        .sum();
    assert_eq!(retired, 119, "P7 frozen removed-section assertion census");
    let new_script = current_script();
    let mut c = Checks::default();
    let mut live = files(&root().join("tests/ui"));
    let case = |p: &PathBuf| p.iter().take(2).collect::<PathBuf>();
    let frozen: std::collections::BTreeSet<PathBuf> = before.keys().map(case).collect();
    let added: std::collections::BTreeSet<PathBuf> =
        live.keys().map(case).filter(|c| !frozen.contains(c)).collect();
    assert_eq!(
        added,
        POST_UNIT.iter().map(PathBuf::from).collect(),
        "P7 post-unit case census"
    );
    live.retain(|p, _| !added.iter().any(|case| p.starts_with(case)));
    // Sidecars that no harness read left the live cases.
    let mut kept = before.clone();
    kept.retain(|p, _| !p.ends_with("stdout-assertions.tsv"));
    assert_eq!(before.len() - kept.len(), 7, "P7 sidecars gone");
    compare_migration(
        &live,
        &kept,
        &new_script,
        "P7 committed goldens",
        &mut c,
    );
    let migration = std::env::var_os("CKC_UR_MIGRATION")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join(".agent/archive/migrations/ur-golden-repin.py"));
    c.require(
        migration.is_file(),
        format!("P7 migration missing: {}", migration.display()),
    );
    if migration.is_file() {
        let sentinel = base.0.join("outside-ui.html");
        let sentinel_bytes =
            fs::read(root().join("tests/ui/green/basic/golden/index.html")).unwrap();
        write(&sentinel, &sentinel_bytes);
        let mut first = None;
        for pass in 1..=2 {
            let start = (c.count, c.failures.len());
            let out = command(
                Path::new("python3"),
                &base.0,
                &["-I", migration.to_str().unwrap(), base.0.to_str().unwrap()],
            );
            c.require(
                out.status.success(),
                format!(
                    "P7 migration pass {pass}: rc={:?} stderr={}",
                    out.status.code(),
                    String::from_utf8_lossy(&out.stderr)
                ),
            );
            let sec5 = root().join(".agent/archive/migrations/sec5-csp-repin.py");
            let out = command(
                Path::new("python3"),
                &base.0,
                &["-I", sec5.to_str().unwrap(), base.0.to_str().unwrap()],
            );
            c.require(
                out.status.success(),
                format!("P7 SEC5 migration pass {pass}: rc={:?}", out.status.code()),
            );
            let sec7 = root().join(".agent/archive/migrations/sec7-usage-repin.py");
            let out = command(
                Path::new("python3"),
                &base.0,
                &["-I", sec7.to_str().unwrap(), base.0.to_str().unwrap()],
            );
            c.require(
                out.status.success(),
                format!("P7 SEC7 migration pass {pass}: rc={:?}", out.status.code()),
            );
            let rd = root().join(".agent/archive/migrations/rd-publication-note.py");
            let out = command(
                Path::new("python3"),
                &base.0,
                &["-I", rd.to_str().unwrap(), base.0.to_str().unwrap()],
            );
            c.require(
                out.status.success(),
                format!("P7 RD migration pass {pass}: rc={:?}", out.status.code()),
            );
            let out = command(
                Path::new("python3"),
                &base.0,
                &[
                    "-I",
                    root().join(REV_K).to_str().unwrap(),
                    base.0.to_str().unwrap(),
                ],
            );
            c.require(
                out.status.success(),
                format!("P7 REV-K migration pass {pass}: rc={:?}", out.status.code()),
            );
            let out = command(
                Path::new("python3"),
                &base.0,
                &[
                    "-I",
                    root().join(DQ10).to_str().unwrap(),
                    base.0.to_str().unwrap(),
                ],
            );
            c.require(
                out.status.success(),
                format!("P7 DQ10 migration pass {pass}: rc={:?}", out.status.code()),
            );
            let out = command(
                Path::new("python3"),
                &base.0,
                &[
                    "-I",
                    root().join(PDL).to_str().unwrap(),
                    base.0.to_str().unwrap(),
                ],
            );
            c.require(
                out.status.success(),
                format!("P7 PDL migration pass {pass}: rc={:?}", out.status.code()),
            );
            let out = command(
                Path::new("python3"),
                &base.0,
                &[
                    "-I",
                    root().join(FRM).to_str().unwrap(),
                    base.0.to_str().unwrap(),
                ],
            );
            c.require(
                out.status.success(),
                format!("P7 FRM migration pass {pass}: rc={:?}", out.status.code()),
            );
            let out = command(
                Path::new("python3"),
                &base.0,
                &[
                    "-I",
                    root().join(LDG).to_str().unwrap(),
                    base.0.to_str().unwrap(),
                ],
            );
            c.require(
                out.status.success(),
                format!("P7 LDG migration pass {pass}: rc={:?}", out.status.code()),
            );
            let after = files(&ui);
            compare_migration(
                &after,
                &before,
                &new_script,
                &format!("P7 replay pass {pass}"),
                &mut c,
            );
            c.require(
                fs::read(&sentinel).unwrap() == sentinel_bytes,
                "P7 migration leaves outside-ui bytes alone",
            );
            if let Some(ref first) = first {
                c.require(*first == after, "P7 second replay byte-identical");
            } else {
                first = Some(after);
            }
            eprintln!(
                "UR P7 replay {pass}: {} checks, {} failures",
                c.count - start.0,
                c.failures.len() - start.1
            );
        }
    }
    c.finish("P7 migration");
}

// Contract agg P2: exact aggregate + combination reports across manifest orders, plus
// green, one-defeat and stage-error controls. CKC_AGG_TEST_BIN selects a prebuilt binary.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const Z: &str = "z\tpz\n";
const A: &str = "a\tpa\n";
const B: &str = "b\tpb\n";
const TAIL: &str = "ckc: formula-cycles ok 0 formula clauses\nckc: derived-entities ok\n";

struct Case(PathBuf);

impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

impl Case {
    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    // Each rule holds until b contributes the fact its negation reads. The two
    // variants in z's payload surround a proved obligation and run in reverse.
    fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("agg-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let case = Case(path);
        let template = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/cs0/document.pl.in"),
        )
        .unwrap();
        let document = |path: &str, id: &str, body: &str| {
            let header = template
                .split_once("% S1:")
                .unwrap()
                .0
                .replacen("@DOC@", id.trim_matches('\''), 1)
                .replace("@DOC@", id);
            case.write(path, &format!("{header}% S1: Guard probe.\n{body}"));
        };
        let event = |id: &str, s, v| {
            format!("guideline_event(actual,'$guideline_id'(product,{id},{s},ref({v}),[]),wait)")
        };
        let proof = |id: &str, s, v| {
            let head = event(id, s, v);
            format!("'$guideline_proof'({id},{s},variant({v}),witness([]),prove([{head}])).\n")
        };
        let guarded =
            |id: &str, v| format!("{} :- \\+ guideline_exclusion(hold).\n", event(id, 1, v));
        let z = "'z-2'";
        document(
            "z",
            z,
            &format!(
                "{}{}% S2: Fact.\n{}.\n",
                guarded(z, 1),
                guarded(z, 2),
                event(z, 2, 1)
            ),
        );
        case.write(
            "pz",
            &[proof(z, 1, 2), proof(z, 2, 1), proof(z, 1, 1)].concat(),
        );
        document("a", "a", &guarded("a", 1));
        case.write("pa", &proof("a", 1, 1));
        document("b", "b", "guideline_exclusion(hold).\n");
        case.write("pb", "");
        case
    }

    #[track_caller]
    fn check(&self, command: &str, manifest: &str, rc: i32, out: &str, err: &str) {
        self.write("manifest", manifest);
        let bin = std::env::var_os("CKC_AGG_TEST_BIN")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into());
        let got = Command::new(bin)
            .args(["v1", command, "manifest"])
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert_eq!(
            (
                got.status.code(),
                std::str::from_utf8(&got.stdout).unwrap(),
                std::str::from_utf8(&got.stderr).unwrap()
            ),
            (Some(rc), out, err),
            "{command}: {manifest:?}"
        );
    }
}

const Z2: &str = "obligation_failed('z-2',1,variant(2))";
const Z1: &str = "obligation_failed('z-2',1,variant(1))";
const A1: &str = "obligation_failed(a,1,variant(1))";
const ORDERS: [([&str; 3], [&str; 3]); 2] = [([Z, A, B], [Z2, Z1, A1]), ([B, A, Z], [A1, Z2, Z1])];

#[test]
fn aggregate_lists_every_defeat() {
    let case = Case::new("aggregate");
    for (rows, failed) in ORDERS {
        let errors = failed.map(|f| format!("ace_to_pl_error(proof,{f}).\n"));
        case.check("aggregate-check", &rows.concat(), 1, "", &errors.concat());
    }
}

#[test]
fn combination_preserves_order_and_later_checks() {
    let case = Case::new("combination");
    for (rows, failed) in ORDERS {
        let found = failed
            .map(|f| format!("ckc: aggregate found {f}\n"))
            .concat();
        let report = format!("ckc: recursion ok 3 documents 3 rule clauses\n{found}{TAIL}");
        case.check("combination-check", &rows.concat(), 1, &report, "");
    }
}

#[test]
fn zero_or_one_defeat_keeps_the_original_triples() {
    let case = Case::new("controls");
    for (rows, docs, rules, obs) in [(String::new(), 0, 0, 0), ([Z, A].concat(), 2, 3, 4)] {
        let meter = format!("aggregate ok {docs} documents {obs} obligations\n");
        case.check(
            "aggregate-check",
            &rows,
            0,
            &format!("ace_to_pl {meter}"),
            "",
        );
        let report =
            format!("ckc: recursion ok {docs} documents {rules} rule clauses\nckc: {meter}{TAIL}");
        case.check("combination-check", &rows, 0, &report, "");
    }
    let rows = [A, B].concat();
    case.check(
        "aggregate-check",
        &rows,
        1,
        "",
        &format!("ace_to_pl_error(proof,{A1}).\n"),
    );
    let report =
        format!("ckc: recursion ok 2 documents 1 rule clauses\nckc: aggregate found {A1}\n{TAIL}");
    case.check("combination-check", &rows, 1, &report, "");
}

#[test]
fn stage_errors_suppress_the_entire_report() {
    let case = Case::new("stages");
    let rows = [Z, B, A].concat();
    let payload = fs::read_to_string(case.0.join("pa")).unwrap();
    for (text, rc, reason) in [
        (
            payload.repeat(2),
            1,
            "proof,duplicate_obligation(a,1,variant(1))",
        ),
        (String::new(), 1, "proof,missing_obligation(a,1)"),
        (
            payload.trim_end().to_owned(),
            2,
            "check_load,payload_term(pa)",
        ),
    ] {
        case.write("pa", &text);
        let err = format!("ace_to_pl_error({reason}).\n");
        case.check("aggregate-check", &rows, rc, "", &err);
        case.check("combination-check", &rows, 2, "", &err);
    }
}

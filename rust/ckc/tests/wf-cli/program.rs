use super::{
    harness,
    reference::{query_text, raw_document as doc},
    support::*,
};
use ckc_kernel::contract;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

const UNDEFINED: &str = "ckc_model_producer(undefined).\n";
const SEEN: &str = "guideline_property(actual,X,seen,pos)";
const WH: &str = "[answer(X,wh(what))]";

fn program() -> PathBuf {
    std::env::var_os("CKC_WF_CLI_PRODUCER")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("prolog/model_producer.pl"))
}
fn launch(s: &Case, mode: &str) -> Command {
    limited(s, mode, [STACK, TABLES])
}
fn limited(s: &Case, mode: &str, limits: [&str; 2]) -> Command {
    let program = program();
    assert!(
        program.is_file(),
        "D11 producer absent: {}",
        program.display()
    );
    let mut cmd = Command::new("swipl");
    cmd.current_dir(&s.0)
        .env("LC_ALL", "C.UTF-8")
        .args(["-q", "-f", "none", "-F", "none"])
        .args(limits)
        .arg("-s")
        .arg(program)
        .args(["-g", "ckc_model_main", "-t", "halt(9)", "--", mode, "paths"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}
struct Server {
    child: Running,
    replies: Receiver<String>,
}
impl Server {
    fn start(s: &Case) -> Self {
        Self::within(s, [STACK, TABLES])
    }
    fn within(s: &Case, limits: [&str; 2]) -> Self {
        s.put("paths", "schema.pl\nk\n");
        let mut child = Running::start(limited(s, "serve", limits).stdin(Stdio::piped()));
        let out = child.0.stdout.take().unwrap();
        let (tx, replies) = mpsc::channel();
        thread::spawn(move || {
            let mut lines = BufReader::new(out);
            loop {
                let mut reply = String::new();
                if lines.read_line(&mut reply).unwrap() == 0 || tx.send(reply).is_err() {
                    break;
                }
            }
        });
        let server = Self { child, replies };
        server.reply("ok\n");
        server
    }
    fn reply(&self, want: &str) {
        let line = self
            .replies
            .recv_timeout(Duration::from_secs(8))
            .expect("serve reply, before EOF or the next request");
        assert_eq!(line, want);
    }
    fn finish(self) {
        assert_eq!(observed(self.child.finish(8)), ok(""));
        assert_eq!(
            self.replies.recv_timeout(Duration::from_secs(2)),
            Err(mpsc::RecvTimeoutError::Disconnected),
            "extra stdout after EOF"
        );
    }
}

struct Request<'a> {
    patients: &'a [&'a str],
    q: Option<Vec<u8>>,
    want: Option<Vec<u8>>,
}
fn ask<'a>(patients: &'a [&'a str], goal: &str, rows: &str, result: &str) -> Request<'a> {
    let q = query_text(goal, rows);
    let answer = answers(&q, result);
    Request {
        patients,
        q: Some(q),
        want: Some(answer),
    }
}
impl Request<'_> {
    fn once(&self, s: &Case) {
        let mut names = vec!["schema.pl", "k"];
        names.extend_from_slice(self.patients);
        s.put("paths", format!("{}\n", names.join("\n")));
        let mut cmd = launch(s, "once");
        cmd.arg("once.out");
        if let Some(q) = &self.q {
            s.put("question", q);
            cmd.arg("question").arg(hash(q));
        }
        let out = Running::start(&mut cmd).finish(8);
        if let Some(want) = &self.want {
            assert_eq!(observed(out), ok(""));
            assert_eq!(
                &fs::read(s.path("once.out")).unwrap(),
                want,
                "D2 bytes from once"
            );
        } else {
            assert_eq!(out.status.code(), Some(1));
            assert!(out.stdout.is_empty());
            assert_eq!(out.stderr, UNDEFINED.as_bytes());
        }
        let _ = fs::remove_file(s.path("once.out"));
    }
    fn serve(&self, s: &Case, server: &mut Server) {
        let mut fields = vec!["serve.out".to_owned()];
        if let Some(q) = &self.q {
            s.put("question", q);
            fields.extend(["question".to_owned(), hash(q)]);
        } else {
            fields.extend([String::new(), String::new()]);
        }
        fields.extend(self.patients.iter().map(|p| (*p).to_owned()));
        writeln!(
            server.child.0.stdin.as_mut().unwrap(),
            "{}",
            fields.join("\t")
        )
        .unwrap();
        server.reply(if self.want.is_some() {
            "ok\n"
        } else {
            UNDEFINED
        });
        if let Some(want) = &self.want {
            assert_eq!(
                &fs::read(s.path("serve.out")).unwrap(),
                want,
                "D2 bytes from serve"
            );
        }
        let _ = fs::remove_file(s.path("serve.out"));
    }
}
fn root(k: &[&str]) -> Case {
    let s = Case::new(&[]);
    s.put("schema.pl", contract::schema_file());
    s.put("k", doc("k", k));
    s
}
fn sequence(s: &Case, steps: &[Request<'_>]) {
    for r in steps {
        r.once(s);
    }
    for reverse in [false, true] {
        let mut server = Server::start(s);
        for i in 0..steps.len() {
            steps[if reverse { steps.len() - 1 - i } else { i }].serve(s, &mut server);
        }
        server.finish();
    }
}

#[test]
fn serve_once_patient_isolation() {
    let s = root(&[
        r"guideline_property(actual,X,seen,pos) :- guideline_event(actual,X,see), \+ guideline_exclusion(block)",
    ]);
    s.put("alice", doc("a", &[GOOD]));
    s.put("bob", doc("b", &["guideline_event(actual,b,see)"]));
    s.put("stop", doc("t", &["guideline_exclusion(block)"]));
    let empty = format!("{VERSION}{}", record("k")).into_bytes();
    let a = format!(
        "{VERSION}{GOOD}.\n{}{}guideline_property(actual,a,seen,pos).\n",
        record("a"),
        record("k")
    )
    .into_bytes();
    sequence(
        &s,
        &[
            Request {
                patients: &[],
                q: None,
                want: Some(empty.clone()),
            },
            Request {
                patients: &["alice"],
                q: None,
                want: Some(a),
            },
            ask(&["bob"], SEEN, WH, "solutions([sol([b])])"),
            ask(&["alice", "stop"], SEEN, WH, "solutions([])"),
            ask(
                &["bob", "alice"],
                SEEN,
                WH,
                "solutions([sol([a]),sol([b])])",
            ),
            ask(&[], SEEN, WH, "solutions([])"),
            Request {
                patients: &[],
                q: None,
                want: Some(empty),
            },
        ],
    );
}
#[test]
fn failed_request_then_recovery() {
    // Direct D11 surface only: an admitted CLI never starts SWI on this loop.
    let s = root(&[
        r"guideline_exclusion(loop) :- guideline_event(actual,a,see), \+ guideline_exclusion(loop)",
    ]);
    s.put("positive", doc("a", &[GOOD]));
    s.put("negative", doc("b", &["guideline_event(actual,b,see)"]));
    let empty = format!("{VERSION}{}", record("k")).into_bytes();
    sequence(
        &s,
        &[
            Request {
                patients: &[],
                q: None,
                want: Some(empty.clone()),
            },
            Request {
                patients: &["positive"],
                q: None,
                want: None,
            },
            ask(&["negative"], GOOD, "[]", "no(finite_failure)"),
            Request {
                patients: &["positive"],
                q: Some(query_text("guideline_exclusion(loop)", "[]")),
                want: None,
            },
            Request {
                patients: &[],
                q: None,
                want: Some(empty),
            },
        ],
    );
}
#[test]
fn a_space_limit_is_a_report_then_recovery() {
    // D11, D12 (b): 90,000 answers pass a table space of 1 MB, then a small patient fits again.
    let s = root(&[
        "guideline_pp(actual,X,with,Y) :- guideline_event(actual,X,a), guideline_event(actual,Y,b)",
    ]);
    let patient = |n: usize| {
        let facts: Vec<String> = (0..n)
            .flat_map(|i| {
                [
                    format!("guideline_event(actual,x{i},a)"),
                    format!("guideline_event(actual,y{i},b)"),
                ]
            })
            .collect();
        doc("p", &facts.iter().map(String::as_str).collect::<Vec<_>>())
    };
    s.put("large", patient(300));
    s.put("small", patient(1));
    let limits = [STACK, "--table-space=1m"];
    let memory = "ckc_model_producer(resource(memory)).\n";
    s.put("paths", "schema.pl\nk\nlarge\n");
    let out = Running::start(limited(&s, "once", limits).arg("once.out")).finish(30);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!((out.stdout, out.stderr), (Vec::new(), memory.into()));
    let mut server = Server::within(&s, limits);
    let mut ask = |patient: &str, want: &str| {
        writeln!(
            server.child.0.stdin.as_mut().unwrap(),
            "serve.out\t\t\t{patient}"
        )
        .unwrap();
        server.reply(want);
    };
    ask("small", "ok\n");
    let small = fs::read(s.path("serve.out")).unwrap();
    ask("large", memory);
    ask("small", "ok\n");
    assert_eq!(fs::read(s.path("serve.out")).unwrap(), small);
    assert!(small.ends_with(b"guideline_pp(actual,x0,with,y0).\n"));
    server.finish();
}
#[test]
fn call_loop_once_and_serve() {
    // D11: one recursive table call, no live negative cycle. Only b is a bar;
    // e1's identity cannot acquire the patient's entity fact through D7.
    let id = "'$guideline_id'(product,k,1,ref(1),[])";
    let rule = format!(
        r"guideline_event(actual,{id},foo) :- guideline_event(actual,p,patient), \+ guideline_exclusion(k)"
    );
    let k = [
        &rule[..],
        "guideline_exclusion(k) :- guideline_event(actual,A,foo), guideline_entity(actual,A,bar,countable)",
        "guideline_property(actual,A,seen,pos) :- guideline_event(actual,A,foo)",
    ];
    let p = [
        "guideline_event(actual,p,patient)",
        "guideline_event(actual,b,foo)",
        "guideline_entity(actual,b,bar,countable)",
    ];
    let expected=format!("guideline_exclusion(k).\n{VERSION}guideline_event(actual,b,foo).\nguideline_event(actual,p,patient).\n{}{}guideline_entity(actual,b,bar,countable).\nguideline_property(actual,b,seen,pos).\n",record("k"),record("patient")).into_bytes();
    let s = root(&k);
    s.put("patient", doc("patient", &p));
    let docs = vec![doc("k", &k), doc("patient", &p)];
    assert_eq!(library(&docs, None, &expected, false), ok(&expected));
    // Firing: the old recipe completes but wrongly adds e1 to this very question.
    let naive=Running::start(Command::new("swipl").args(["-q","-f","none","-F","none","-g",
        "table(guideline_event/3),table(guideline_property/4),table(guideline_exclusion/1),table(guideline_entity/4),consult([k,patient]),findall(X,guideline_property(actual,X,seen,pos),Xs),sort(Xs,S),write_term(S,[quoted(true),ignore_ops(true),nl(true)]),halt(0)","-t","halt(9)"])
        .env("LC_ALL","C.UTF-8").current_dir(&s.0).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())).finish(8);
    assert_eq!(observed(naive), ok(format!("[b,{id}]\n")));
    sequence(
        &s,
        &[
            ask(&["patient"], SEEN, WH, "solutions([sol([b])])"),
            Request {
                patients: &["patient"],
                q: None,
                want: Some(expected.clone()),
            },
            ask(&[], SEEN, WH, "solutions([])"),
        ],
    );
    let real = Case::new(&docs);
    real.twice(&mut real.command(MODEL), &ok(&expected));
}

#[test]
fn a_grouped_negation_waits_for_its_table() {
    // D11's own predicate of a conjunction: its call meets the head of the rule that holds it.
    let id = "'$guideline_id'(product,k,1,ref(1),[])";
    let rule = format!(
        r"guideline_event(actual,{id},foo) :- guideline_event(actual,p,patient), \+ (guideline_event(actual,A,foo), guideline_entity(actual,A,bar,countable))"
    );
    let k = [
        &rule[..],
        "guideline_property(actual,A,seen,pos) :- guideline_event(actual,A,foo)",
    ];
    let p = [
        "guideline_event(actual,p,patient)",
        "guideline_event(actual,b,foo)",
        "guideline_entity(actual,b,bar,countable)",
    ];
    let expected = format!("{VERSION}guideline_event(actual,b,foo).\nguideline_event(actual,p,patient).\n{}{}guideline_entity(actual,b,bar,countable).\nguideline_property(actual,b,seen,pos).\n", record("k"), record("patient")).into_bytes();
    let s = root(&k);
    s.put("patient", doc("patient", &p));
    let docs = vec![doc("k", &k), doc("patient", &p)];
    assert_eq!(library(&docs, None, &expected, false), ok(&expected));
    sequence(
        &s,
        &[
            ask(&["patient"], SEEN, WH, "solutions([sol([b])])"),
            Request {
                patients: &["patient"],
                q: None,
                want: Some(expected),
            },
            ask(&[], SEEN, WH, "solutions([])"),
        ],
    );
}

#[test]
fn keyed_and_unkeyed_reads() {
    let id = "'$guideline_id'(product,k,1,ref(2),[])";
    let s = root(&[
        &format!("guideline_arg(actual,{id},1,alice)"),
        "guideline_arg(actual,e,1,bob)",
        &format!("guideline_cardinality(actual,{id},na,exactly,10)"),
        "guideline_cardinality(actual,e,na,exactly,2)",
    ]);
    sequence(
        &s,
        &[
            ask(
                &[],
                &format!("guideline_arg(actual,{id},1,X)"),
                WH,
                "solutions([sol([alice])])",
            ),
            ask(
                &[],
                "guideline_arg(actual,e,1,X)",
                WH,
                "solutions([sol([bob])])",
            ),
            ask(
                &[],
                "','(guideline_arg(actual,E,1,X),guideline_cardinality(actual,E,na,exactly,N))",
                "[answer(N,wh(what)),answer(X,wh(what))]",
                "solutions([sol([2,bob]),sol([10,alice])])",
            ),
            ask(
                &[],
                "guideline_cardinality(actual,E,na,exactly,X)",
                WH,
                "solutions([sol([2]),sol([10])])",
            ),
        ],
    );
}

#[test]
fn serve_generated_orders() {
    let s = root(&[
        r"guideline_property(actual,X,seen,pos) :- guideline_event(actual,X,see), \+ guideline_exclusion(block)",
    ]);
    s.put("alice", doc("a", &[GOOD]));
    s.put("stop", doc("b", &["guideline_exclusion(block)"]));
    let cases = [
        ask(&[], SEEN, WH, "solutions([])"),
        ask(&["alice"], SEEN, WH, "solutions([sol([a])])"),
        ask(&["stop", "alice"], SEEN, WH, "solutions([])"),
    ];
    for r in &cases {
        r.once(&s);
    }
    harness::check(6, proptest::collection::vec(0_usize..3, 1..20), |order| {
        let mut server = Server::start(&s);
        for i in order {
            cases[i].serve(&s, &mut server);
        }
        server.finish();
        Ok(())
    });
}

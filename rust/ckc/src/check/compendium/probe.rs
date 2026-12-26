// Access evidence (contract cmp D3 + D4): `probe` asks each artifact without credentials, `apply` writes
// what the answers show into a report or into the table. A verdict classifies the answer's bytes, because
// a 2xx describes the request: an anti-bot page, a cookie page or an empty body also answer 200.
use super::super::par;
use super::super::text::{fold, strip};
use super::merge::{Report, finish};
use super::*;
use std::collections::BTreeMap;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const HEADER: &str = "url\tverdict\thttp\ttype\tbytes\tfinal";
// A burst against one host earns throttle answers that read as refusals.
const GAP: Duration = Duration::from_millis(1500);
const TRIES: usize = 3;
const BODY: u64 = 65_536;
const READER: &str = "https://r.jina.ai/";
const BROWSER: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/150.0.0.0 Safari/537.36";
// The text proxy answers a command-line client + refuses a browser's name.
const CLIENT: &str = "curl/8";

const CHALLENGES: [(&str, &str); 7] = [
    ("just a moment", "cloudflare"),
    ("enable javascript and cookies to continue", "cloudflare"),
    ("errors.edgesuite.net", "akamai"),
    ("human-verification", "human verification"),
    ("human verification", "human verification"),
    ("are you a robot", "human verification"),
    ("captcha", "human verification"),
];
const GATES: [&str; 13] = [
    "sign in to view",
    "sign in to access",
    "sign in to read",
    "sign in to continue",
    "purchase this article",
    "purchase article",
    "purchase pdf",
    "get access",
    "get full text access",
    "institutional login",
    "institutional access required",
    "members only",
    "member only",
];
// Pages that a client without cookies lands on, with status 200 + none of the artifact.
const COOKIE_PAGES: [&str; 4] = [
    "/action/cookieabsent",
    "/action/cookieset",
    "/action/showlogin",
    "cookieset=",
];
const READER_ERRORS: [&str; 5] = [
    "warning: target url returned error",
    "title: just a moment",
    "title: access denied",
    "title: error",
    "title: not found",
];

struct Answer {
    // `Err` = curl's exit status: no answer came.
    http: std::result::Result<u16, i32>,
    kind: String,
    url: String,
    body: Vec<u8>,
}
fn fetch(url: &str, agent: &str, seconds: &str) -> Result<Answer> {
    // The first bytes decide, so the pipe closes on a long body: curl then ends with 23 + still
    // reports the answer it got.
    let mut child = Command::new("curl")
        .args(["-sSL", "--compressed", "--max-redirs", "10"])
        // The web alone, on the way too: curl's own list also follows a page to an FTP site.
        .args(["--proto", "=http,https", "--proto-redir", "=http,https"])
        .args(["--max-time", seconds, "-A", agent])
        .args([
            "-w",
            "%{stderr}\n%{http_code}\t%{content_type}\t%{url_effective}",
        ])
        .args(["--", url])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| fail("probe", format!("curl: {e}")))?;
    let (mut body, mut report) = (vec![], String::new());
    let read = child
        .stdout
        .take()
        .map(|out| out.take(BODY).read_to_end(&mut body));
    let told = child
        .stderr
        .take()
        .map(|mut e| e.read_to_string(&mut report));
    let status = child
        .wait()
        .map_err(|e| fail("probe", format!("curl: {e}")))?;
    if let (Some(Err(e)), _) | (_, Some(Err(e))) = (read, told) {
        return Err(fail("probe", format!("curl: {e}")));
    }
    // A status line whose body broke off is no answer, unless the prefix that decides came whole.
    let exit = status.code().unwrap_or(-1);
    let answered = exit == 0 || body.len() as u64 == BODY;
    // The server words the cell in the middle: a tab in it moves neither of its neighbours.
    let line = report.lines().last().unwrap_or("");
    let (code, rest) = line.split_once('\t').unwrap_or((line, ""));
    let (kind, url) = rest.rsplit_once('\t').unwrap_or((rest, ""));
    let code = code.parse().ok();
    Ok(Answer {
        http: code.filter(|c| *c > 0 && answered).ok_or(exit),
        kind: strip(kind).to_owned(),
        url: strip(url).to_owned(),
        body,
    })
}

fn sign(body: &str, script_word: bool) -> Option<String> {
    let stands = |s: &str| body.contains(s) && !(script_word && s == "captcha");
    let (_, by) = CHALLENGES.iter().find(|(s, _)| stands(s))?;
    Some(format!("challenge({by})"))
}
fn gate(body: &str) -> Option<String> {
    let mark = GATES.iter().find(|s| body.contains(*s))?;
    Some(format!("gated({mark})"))
}
fn verdict(a: &Answer) -> String {
    let code = match a.http {
        Ok(code) => code,
        Err(exit) => return format!("error({exit})"),
    };
    let pdf = a.body.starts_with(b"%PDF-");
    let body = fold(&String::from_utf8_lossy(&a.body));
    // A gate or a challenge names itself whatever status carried it. The bare word needs more: a page's
    // form script carries it too, while a page that asks for one is short.
    let script_word = (200..300).contains(&code) && a.body.len() as u64 >= BODY;
    if !pdf && let Some(sign) = sign(&body, script_word).or_else(|| gate(&body)) {
        return sign;
    }
    let landed = fold(&a.url);
    if COOKIE_PAGES.iter().any(|p| landed.contains(p)) {
        return "challenge(cookie page)".into();
    }
    if !(200..300).contains(&code) {
        return format!("http({code})");
    }
    if a.body.iter().all(u8::is_ascii_whitespace) {
        return format!("empty({code})");
    }
    "open".into()
}
// The proxy reads what a script is refused: a body of its own size without a sign or an error mark
// shows that the refusal was the transport's.
fn read_by_proxy(a: &Answer) -> bool {
    let body = fold(&String::from_utf8_lossy(&a.body));
    a.http.is_ok_and(|c| (200..300).contains(&c))
        && a.body.len() > 800
        && sign(&body, false).or_else(|| gate(&body)).is_none()
        && !READER_ERRORS.iter().any(|e| body.contains(e))
}
fn transient(verdict: &str) -> bool {
    let inner = |mark: &str| verdict.strip_prefix(mark).and_then(|s| s.strip_suffix(')'));
    verdict.starts_with("error(")
        || verdict.starts_with("empty(")
        || inner("http(")
            .is_some_and(|c| ["403", "408", "425", "429"].contains(&c) || c.starts_with('5'))
}

// One request at a time to one host: the lock spans the request, + the next one waits `GAP` from its end.
#[derive(Default)]
struct Host(Mutex<Option<Instant>>);
impl Host {
    fn ask(&self, url: &str, agent: &str, seconds: &str) -> Result<Answer> {
        let mut last = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(end) = *last {
            std::thread::sleep(GAP.saturating_sub(end.elapsed()));
        }
        let answer = fetch(url, agent, seconds);
        *last = Some(Instant::now());
        answer
    }
}
// One server = one queue: its name has no case, + the scheme's own port adds nothing to it.
fn host(url: &str) -> String {
    let (scheme, rest) = url.split_once("://").unwrap_or(("https", url));
    let name = rest.split(['/', '?', '#']).next().unwrap_or("");
    let name = name.to_ascii_lowercase();
    let plain = scheme.eq_ignore_ascii_case("http");
    let port = if plain { ":80" } else { ":443" };
    name.strip_suffix(port).unwrap_or(&name).to_owned()
}
// A refusal that can be the transport's: the proxy is asked before the row carries it.
fn refused(verdict: &str) -> bool {
    ["challenge(", "empty(", "error("]
        .iter()
        .any(|p| verdict.starts_with(p))
        || ["http(401)", "http(403)", "http(405)"].contains(&verdict)
        || transient(verdict)
}
fn evidence(url: &str, own: &Host, proxy: &Host) -> Result<String> {
    let mut tries = 0;
    let (answer, verdict) = loop {
        let answer = own.ask(url, BROWSER, "45")?;
        let verdict = verdict(&answer);
        tries += 1;
        if !transient(&verdict) || tries == TRIES {
            break (answer, verdict);
        }
        // A throttled host answers again after a rest.
        std::thread::sleep(Duration::from_secs(3u64.pow(tries as u32)));
    };
    let verdict = if refused(&verdict)
        && host(url) != host(READER)
        && read_by_proxy(&proxy.ask(&format!("{READER}{url}"), CLIENT, "90")?)
    {
        "open(reader)".into()
    } else {
        verdict
    };
    let http = answer.http.map_or("-".to_owned(), |c| c.to_string());
    // What the server worded: a cell holds no tab, + nothing that a terminal obeys.
    let cell = |s: &str| {
        let plain = |c: char| c.is_control() || crate::display::control(c);
        if s.is_empty() {
            "-".into()
        } else {
            s.replace(plain, " ")
        }
    };
    let (kind, last) = (cell(&answer.kind), cell(&answer.url));
    Ok(format!(
        "{url}\t{verdict}\t{http}\t{kind}\t{}\t{last}",
        answer.body.len()
    ))
}

pub(super) fn probe(out: &str, of: &[String]) -> Result {
    let rows = match of {
        [report] if Path::new(report).is_file() => Report::read(report)?.rows,
        _ => {
            let t = Tables::load()?;
            if let Some(org) = of.iter().find(|org| t.orgs.iter().all(|o| o[0] != **org)) {
                return Err(violation("probe", format!("no such organization: {org}")));
            }
            let named = |r: &Row| of.is_empty() || names(&r[0]).any(|n| of.iter().any(|o| o == n));
            t.rows.into_iter().filter(named).collect()
        }
    };
    let mut urls: Vec<&str> = vec![];
    let mut hosts: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for r in rows.iter().filter(|r| !r[4].starts_with("excluded(")) {
        // A report reaches here before any merge has read its rows.
        if !web(&r[2]) {
            let detail = format!("URL lacks http(s) scheme: {}", r[2]);
            return Err(violation("probe", detail));
        }
        if !urls.contains(&r[2].as_str()) {
            hosts.entry(host(&r[2])).or_default().push(urls.len());
            urls.push(&r[2]);
        }
    }
    // Hosts count the requests of a machine, so one probe runs at a time.
    let lock = git_text(&[
        "rev-parse",
        "--path-format=absolute",
        "--git-path",
        "ckc-probe.lock",
    ])?;
    std::fs::File::create(strip(&lock))
        .and_then(|f| f.lock().map(|()| f))
        .map_err(|e| fail("probe", format!("{}: {e}", strip(&lock))))
        .and_then(|_lock| {
            let proxy = Host::default();
            let hosts: Vec<Vec<usize>> = hosts.into_values().collect();
            let answers = par::map(&hosts, |list| {
                let own = Host::default();
                list.iter()
                    .map(|&i| Ok((i, evidence(urls[i], &own, &proxy)?)))
                    .collect::<Result<Vec<_>>>()
            })?;
            let mut lines: Vec<_> = answers.into_iter().flatten().collect();
            lines.sort();
            let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
            let mut table = format!("{HEADER}\n");
            for (_, line) in &lines {
                table.push_str(line);
                table.push('\n');
                let verdict = line.split('\t').nth(1).unwrap_or("");
                *counts
                    .entry(verdict.split('(').next().unwrap_or(""))
                    .or_default() += 1;
                if verdict != "open" {
                    println!(
                        "ckc: probe: {verdict} {}",
                        line.split('\t').next().unwrap_or("")
                    );
                }
            }
            std::fs::write(out, table).map_err(|e| fail("probe", format!("{out}: {e}")))?;
            let counts: Vec<_> = counts.iter().map(|(v, n)| format!("{v}={n}")).collect();
            println!("ckc: probe ok {} urls: {}", lines.len(), counts.join(" "));
            Ok(())
        })
}

// What the evidence changes in a row: access + status, or nothing. A refused answer never takes back an
// access that a person or an earlier answer established: only the artifact's absence does.
fn applied(r: &Row, verdict: &str) -> Option<[String; 2]> {
    let pending = r[4].starts_with("provisional(access ");
    if r[3] == "unverified" && pending && verdict.starts_with("open") {
        return Some(["open".into(), "unqueued".into()]);
    }
    let absent = ["http(404)", "http(410)"].contains(&verdict);
    let lost = r[3] == "open" && r[4] == "unqueued" && absent;
    let was = r[3] == "unverified" && pending && !verdict.starts_with("open");
    (lost || was).then(|| {
        [
            "unverified".into(),
            format!("provisional(access unverified: {verdict})"),
        ]
    })
}
pub(super) fn apply(evidence: &str, report: Option<&str>) -> Result {
    let table = text(Path::new(evidence), "probe")?;
    let mut lines = table.lines();
    if lines.next() != Some(HEADER) {
        return Err(violation(
            "probe",
            format!("{evidence}: not an evidence file"),
        ));
    }
    let verdicts: BTreeMap<&str, &str> = lines
        .filter_map(|l| {
            let mut cells = l.split('\t');
            Some((cells.next()?, cells.next()?))
        })
        .collect();
    let mut notes = vec![];
    let mut change = |r: &mut Row| {
        let Some(&verdict) = verdicts.get(r[2].as_str()) else {
            return;
        };
        if let Some(now) = applied(r, verdict).filter(|now| r[3..5] != now[..]) {
            notes.push(format!(
                "{} {} -> {} {}: {}",
                r[3], r[4], now[0], now[1], r[2]
            ));
            [r[3], r[4]] = now;
        } else if verdict.starts_with("gated(") && ["open", "unverified"].contains(&r[3].as_str()) {
            notes.push(format!("a person names the gate, {verdict}: {}", r[2]));
        }
    };
    let Some(path) = report else {
        let mut t = Tables::load()?;
        t.rows.iter_mut().for_each(&mut change);
        return finish(t, notes, vec![]);
    };
    // A report keeps its other lines: comments, order.
    Report::read(path)?;
    let mut out = String::new();
    for line in text(Path::new(path), "compendium")?.lines() {
        let cells = line.strip_prefix("row\t").map(|row| row.split('\t'));
        let row: Option<Row> = cells.and_then(|c| {
            let cells: Vec<String> = c.map(|c| strip(c).to_owned()).collect();
            cells.try_into().ok()
        });
        match row {
            Some(mut r) => {
                change(&mut r);
                out.push_str(&format!("row\t{}\n", r.join("\t")));
            }
            None => out.push_str(&format!("{line}\n")),
        }
    }
    for note in notes {
        println!("ckc: compendium: {note}");
    }
    std::fs::write(path, out).map_err(|e| fail("compendium", format!("{path}: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn one_server_has_one_name() {
        for url in [
            "https://A.Example/1",
            "https://a.example:443?q",
            "http://a.example:80/2",
            "a.example#x",
        ] {
            assert_eq!(host(url), "a.example", "{url}");
        }
        assert_eq!(host("http://a.example:443/1"), "a.example:443");
        assert_eq!(host("https://a.example:8080/1"), "a.example:8080");
    }

    #[test]
    fn a_verdict_reads_the_answer_not_the_status() {
        let answer = |http, url: &str, body: &[u8]| Answer {
            http,
            kind: "text/html".into(),
            url: url.into(),
            body: body.into(),
        };
        let long = |s: &[u8]| [s, &vec![b'x'; BODY as usize - s.len()]].concat();
        let at = "https://host.example/a";
        for (a, want) in [
            (answer(Ok(200), at, b"<p>Recommendation 1"), "open"),
            (answer(Ok(200), at, b" \n"), "empty(200)"),
            (answer(Ok(202), at, b""), "empty(202)"),
            (answer(Ok(404), at, b"Page not found"), "http(404)"),
            (answer(Err(28), at, b""), "error(28)"),
            (
                answer(Ok(403), at, b"<title>Just a moment...</title>"),
                "challenge(cloudflare)",
            ),
            (
                answer(Ok(200), at, b"Sign in to VIEW this article"),
                "gated(sign in to view)",
            ),
            (answer(Ok(200), at, b"%PDF-1.7 captcha get access"), "open"),
            (
                answer(Ok(200), at, b"Solve the CAPTCHA"),
                "challenge(human verification)",
            ),
            (answer(Ok(200), at, &long(b"{captcha:1}")), "open"),
            (
                answer(Ok(403), at, &long(b"captcha")),
                "challenge(human verification)",
            ),
            (
                answer(Ok(200), at, &long(b"Just a moment")),
                "challenge(cloudflare)",
            ),
            (
                answer(Ok(200), "https://host.example/action/cookieAbsent", b"<p>x"),
                "challenge(cookie page)",
            ),
        ] {
            assert_eq!(verdict(&a), want);
        }
    }

    #[test]
    fn the_proxy_answers_for_a_refusal_with_a_text_of_its_own() {
        let answer = |http, size: usize, mark: &str| Answer {
            http,
            kind: "text/plain".into(),
            url: String::new(),
            body: [mark.as_bytes(), &vec![b'x'; size - mark.len()]].concat(),
        };
        assert!(read_by_proxy(&answer(Ok(200), 801, "")));
        for (http, size, mark) in [
            (Ok(200), 800, ""),
            (Ok(404), 900, ""),
            (Err(28), 900, ""),
            (Ok(200), 900, "Just a moment"),
            (Ok(200), 900, "Sign in to view"),
            (Ok(200), 900, "Title: Access denied"),
        ] {
            assert!(!read_by_proxy(&answer(http, size, mark)), "{http:?} {mark}");
        }
        for verdict in [
            "challenge(cloudflare)",
            "empty(200)",
            "error(28)",
            "http(401)",
            "http(403)",
            "http(405)",
            "http(429)",
            "http(503)",
        ] {
            assert!(refused(verdict), "{verdict}");
        }
        for verdict in ["open", "http(404)", "http(410)", "gated(get access)"] {
            assert!(!refused(verdict), "{verdict}");
        }
    }

    #[test]
    fn an_answer_moves_a_pending_row_or_takes_a_lost_artifact_back() {
        let pending = "provisional(access probe pending)";
        for (access, status, verdict, want) in [
            ("unverified", pending, "open", Some("open")),
            ("unverified", pending, "open(reader)", Some("open")),
            ("unverified", pending, "http(403)", Some("unverified")),
            ("open", "unqueued", "http(404)", Some("unverified")),
            ("open", "unqueued", "http(410)", Some("unverified")),
            ("open", "unqueued", "http(403)", None),
            ("open", "unqueued", "open", None),
            ("open", "done", "http(404)", None),
            ("open", pending, "http(403)", None),
            ("open", pending, "open", None),
            ("unverified", "unqueued", "http(404)", None),
            ("unverified", "excluded(retired)", "open", None),
            ("unverified", "excluded(retired)", "http(403)", None),
        ] {
            let row = [
                "Agency",
                "Alpha",
                "https://a.example/a",
                access,
                status,
                "-",
            ]
            .map(String::from);
            let now = applied(&row, verdict);
            let now = now.as_ref().map(|[access, _]| access.as_str());
            assert_eq!(now, want, "{access} {status} {verdict}");
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ckc-probe-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    // One answer of a local web server, whatever it is asked.
    fn serve(answer: String) -> (String, std::thread::JoinHandle<()>) {
        use std::io::Write;
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!(
            "http://127.0.0.1:{}/a",
            listener.local_addr().unwrap().port()
        );
        let server = std::thread::spawn(move || {
            let (mut client, _) = listener.accept().unwrap();
            let _ = client.read(&mut [0; 4096]);
            client.write_all(answer.as_bytes()).unwrap();
        });
        (url, server)
    }

    // curl reads a local file as readily as a web page: a row without a web address stops the probe
    // before any request, and the request itself is bound to the web.
    #[test]
    fn a_probe_asks_web_addresses_alone() {
        let dir = scratch("web");
        let local = dir.join("local.txt");
        std::fs::write(&local, "local bytes\n").unwrap();
        let url = format!("file://{}", local.display());
        let report = dir.join("report.tsv");
        let row = format!(
            "row\tAgency\tAlpha (2024)\t{url}\tunverified\tprovisional(access probe pending)\t-\n"
        );
        std::fs::write(&report, row).unwrap();
        let out = dir.join("evidence.tsv");
        let refused = probe(
            out.to_str().unwrap(),
            &[report.to_str().unwrap().to_owned()],
        );
        let told = refused
            .err()
            .map(|f| String::from_utf8_lossy(&f.out).into_owned());
        let wanted = format!("ckc: probe: URL lacks http(s) scheme: {url}\n");
        assert_eq!(told.as_deref(), Some(wanted.as_str()));
        assert!(!out.exists(), "the refused probe wrote its evidence");
        let answer = fetch(&url, CLIENT, "5").unwrap();
        assert!(answer.body.is_empty(), "curl read {url}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    // A web page cannot send the probe on to another kind of server either.
    #[test]
    fn a_redirect_stays_on_the_web() {
        let other = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        other.set_nonblocking(true).unwrap();
        let to = format!("ftp://127.0.0.1:{}/a", other.local_addr().unwrap().port());
        let (from, server) = serve(format!(
            "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        ));
        let answer = fetch(&from, CLIENT, "3").unwrap();
        server.join().unwrap();
        assert!(other.accept().is_err(), "curl followed {from} to {to}");
        assert_eq!(
            answer.http,
            Err(1),
            "curl's exit for a protocol it may not use"
        );
    }

    // A server words its own content type: none of it leaves its cell or reaches a terminal as a
    // control character.
    #[test]
    fn a_server_writes_its_own_cell_alone() {
        let body = "<p>Recommendation 1 of the guideline</p>";
        let (url, server) = serve(format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\u{1b}[31mRED\u{7}\tx\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ));
        let row = evidence(&url, &Host::default(), &Host::default()).unwrap();
        server.join().unwrap();
        assert_eq!(
            row,
            format!(
                "{url}\topen\t200\ttext/html [31mRED  x\t{}\t{url}",
                body.len()
            )
        );
    }

    // A harvested title reaches a terminal in a refusal line: a record holds no control character.
    #[test]
    fn a_report_holds_no_control_character() {
        let dir = scratch("report");
        let path = dir.join("report.tsv");
        let row =
            "row\tAgency\tAl\u{1b}]0;x\u{7}pha (2024)\thttps://a.example/a\topen\tunqueued\t-\n";
        std::fs::write(&path, format!("# a comment\n{row}")).unwrap();
        let path = path.to_str().unwrap();
        let refused = Report::read(path).err();
        let told = refused.map(|f| String::from_utf8_lossy(&f.out).into_owned());
        assert_eq!(
            told,
            Some(format!("ckc: compendium: {path}:2: not a record\n"))
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}

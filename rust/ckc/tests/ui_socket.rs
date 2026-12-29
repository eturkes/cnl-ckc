// `ckc ui serve` over a real loopback socket (.agent/archive/contracts/harness.md H7;
// native assertions of the M5.5 socket smoke). Fixture = tests/ui/green/basic/tree
// committed into a private git repository; oracles = `ckc ui request` on the
// same corpus. Linux only: listener scope = /proc/net/tcp.
// CKC_UI_TEST_BIN selects a prebuilt executable (red replay).
#![cfg(target_os = "linux")]

#[path = "support/copy_tree.rs"]
mod copy_tree;
#[path = "support/locks.rs"]
mod locks;
#[path = "support/site.rs"]
mod site;
use copy_tree::copy_tree;
use site::{GIT_ENV, inventory, run};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn program() -> PathBuf {
    std::env::var_os("CKC_UI_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")))
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

// default-src covers fetches only: framing (clickjacking of the decision form),
// form targets + <base> need their own directives (SEC F1). The referrer policy names this site to itself
// alone; a stricter one hides the origin of the decision form (contract frm).
fn hardened(response: &Response, what: &str) {
    assert_eq!(response.header("Referrer-Policy"), "same-origin", "{what}");
    let csp = response.header("Content-Security-Policy");
    for directive in [
        "frame-ancestors 'none'",
        "form-action 'self'",
        "base-uri 'none'",
    ] {
        assert!(
            csp.split("; ").any(|d| d == directive),
            "{what}: CSP lacks {directive}: {csp}"
        );
    }
}

struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}
impl Response {
    fn header(&self, name: &str) -> &str {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
            .unwrap_or_else(|| panic!("missing header {name}"))
    }
}

// HTTP/1.1 with `Connection: close`; the response ends at EOF.
fn http(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> std::io::Result<Response> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let mut request = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    if method == "POST" {
        request += &format!("Content-Length: {}\r\n", body.len());
    }
    if !headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("Host")) {
        request += &format!("Host: 127.0.0.1:{port}\r\n");
    }
    for (k, v) in headers {
        request += &format!("{k}: {v}\r\n");
    }
    request += "\r\n";
    stream.write_all(request.as_bytes())?;
    stream.write_all(body)?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("header end");
    let head = String::from_utf8(raw[..split].to_vec()).unwrap();
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let headers = lines
        .map(|l| {
            let (k, v) = l.split_once(": ").unwrap();
            (k.to_owned(), v.to_owned())
        })
        .collect();
    Ok(Response {
        status,
        headers,
        body: raw[split + 4..].to_vec(),
    })
}

fn field(page: &[u8], name: &str) -> String {
    let text = String::from_utf8_lossy(page);
    let key = format!("name=\"{name}\" value=\"");
    let start = text
        .find(&key)
        .unwrap_or_else(|| panic!("hidden field {name}"))
        + key.len();
    text[start..start + text[start..].find('"').unwrap()].to_owned()
}

fn form(hidden: &[(&str, String)], reviewer: &str) -> String {
    let enc = |s: &str| -> String {
        s.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    (b as char).to_string()
                }
                b' ' => "+".into(),
                _ => format!("%{b:02X}"),
            })
            .collect()
    };
    let mut pairs: Vec<(String, String)> = hidden
        .iter()
        .map(|(k, v)| ((*k).to_owned(), v.clone()))
        .collect();
    pairs.extend([
        ("verdict".into(), "approved".into()),
        ("reviewer".into(), reviewer.into()),
        ("comment".into(), "socket decision".into()),
    ]);
    pairs
        .iter()
        .map(|(k, v)| format!("{}={}", enc(k), enc(v)))
        .collect::<Vec<_>>()
        .join("&")
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn private_dir(path: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(path).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    path.to_path_buf()
}

// `ckc ui serve` with no browser launcher in reach: it prints the sign-in address.
fn serve(port: u16, tree: &Path, cwd: &Path, tmp: &Path, run: &Path) -> Command {
    let mut command = Command::new(program());
    command
        .args(["ui", "serve", &port.to_string(), tree.to_str().unwrap()])
        .current_dir(cwd)
        .envs(GIT_ENV)
        .env("TMPDIR", tmp)
        .env("XDG_RUNTIME_DIR", run)
        .env_remove("BROWSER")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WSL_DISTRO_NAME")
        .stdin(Stdio::null());
    command
}

fn printed_address(stdout: &Path, port: u16) -> String {
    let prefix = "ui: no browser opened. Open this address: ";
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let text = fs::read_to_string(stdout).unwrap_or_default();
        if let Some(line) = text.lines().find(|l| l.starts_with(prefix)) {
            let address = line[prefix.len()..].to_owned();
            let session = address
                .strip_prefix(&format!("http://127.0.0.1:{port}/session/"))
                .unwrap_or_else(|| panic!("sign-in address: {address}"));
            assert!(
                session.len() == 64
                    && session
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            );
            return address;
        }
        assert!(Instant::now() < deadline, "server startup: 120 s ({text})");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn free_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

// tests/ui/green/basic/tree committed into a private repository under rust/target.
fn fixture(name: &str) -> (Scratch, PathBuf, PathBuf) {
    let work = Scratch(root().join(format!(
        "rust/target/ui-socket/{}-{name}",
        std::process::id()
    )));
    let _ = fs::remove_dir_all(&work.0);
    let (tree, tmp) = (work.0.join("tree"), work.0.join("tmp"));
    fs::create_dir_all(&tmp).unwrap();
    copy_tree(&root().join("tests/ui/green/basic/tree"), &tree);
    run(&["git", "init", "-q", "-b", "main"], &tree, &tmp);
    run(&["git", "add", "-A"], &tree, &tmp);
    run(
        &["git", "commit", "-q", "-m", "socket fixture"],
        &tree,
        &tmp,
    );
    (work, tree, tmp)
}

#[test]
fn serve_get_post_cas_and_cleanup_over_loopback() {
    let work = Scratch(root().join(format!("rust/target/ui-socket/{}", std::process::id())));
    let _ = fs::remove_dir_all(&work.0);
    let (tree, oracle, tmp) = (
        work.0.join("tree"),
        work.0.join("oracle"),
        work.0.join("tmp"),
    );
    fs::create_dir_all(&tmp).unwrap();
    copy_tree(&root().join("tests/ui/green/basic/tree"), &tree);
    run(&["git", "init", "-q", "-b", "main"], &tree, &tmp);
    run(&["git", "add", "-A"], &tree, &tmp);
    run(
        &["git", "commit", "-q", "-m", "socket fixture"],
        &tree,
        &tmp,
    );
    // A later commit that leaves every ACE file alone: the ledger row must record
    // this viewed HEAD, not the last commit that touched the document's ACE text.
    fs::write(tree.join("NOTES.txt"), "viewed-commit probe\n").unwrap();
    run(&["git", "add", "-A"], &tree, &tmp);
    run(&["git", "commit", "-q", "-m", "later commit"], &tree, &tmp);
    let revision = String::from_utf8(run(&["git", "rev-parse", "HEAD"], &tree, &tmp))
        .unwrap()
        .trim()
        .to_owned();
    run(
        &[
            "git",
            "clone",
            "-q",
            "--shared",
            tree.to_str().unwrap(),
            "oracle",
        ],
        &work.0,
        &tmp,
    );

    // A port the kernel just handed out; freed before the server binds it.
    let port = TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let stderr_path = work.0.join("serve.stderr");
    let stdout_path = work.0.join("serve.stdout");
    let run_dir = private_dir(&work.0.join("run"));
    let server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(File::create(&stderr_path).unwrap())
            .spawn()
            .unwrap(),
    );
    let signin = printed_address(&stdout_path, port);
    // Without the launch cookie every route answers the session page, before any snapshot.
    let closed = http(port, "GET", "/index.html", &[], b"").unwrap();
    assert_eq!(closed.status, 403);
    assert!(contains(
        &closed.body,
        b"<title>Open the review site from ckc</title>"
    ));
    hardened(&closed, "session 403");
    let session = signin.rsplit('/').next().unwrap().to_owned();
    let entered = http(port, "GET", &format!("/session/{session}"), &[], b"").unwrap();
    assert_eq!(
        (
            entered.status,
            entered.header("Location"),
            entered.header("Set-Cookie")
        ),
        (
            303,
            "/",
            format!("ckc-session-{port}={session}; HttpOnly; SameSite=Lax; Path=/").as_str()
        ),
        "sign-in: Lax keeps the cookie on the redirect that follows a file: page"
    );
    let cookie = format!("ckc-session-{port}={session}");
    let other = format!("ckc-session-{port}={}", "0".repeat(64));
    assert_eq!(
        http(port, "GET", "/", &[("Cookie", other.as_str())], b"")
            .unwrap()
            .status,
        403,
        "a cookie of another session"
    );
    let jar = [("Cookie", cookie.as_str())];
    let index = http(port, "GET", "/index.html", &jar, b"").unwrap();
    assert_eq!(index.status, 200);
    let listening: Vec<String> = fs::read_to_string("/proc/net/tcp")
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| l.split_whitespace().map(str::to_owned).collect::<Vec<_>>())
        .filter(|f| f[1].ends_with(&format!(":{port:04X}")) && f[3] == "0A")
        .map(|f| f[1].clone())
        .collect();
    assert_eq!(
        listening,
        [format!("0100007F:{port:04X}")],
        "one loopback-only listener"
    );

    let page_path = "/g/alpha/doc/a-10.html";
    let page = http(port, "GET", page_path, &jar, b"").unwrap();
    assert_eq!(page.status, 200);
    let csrf = field(&page.body, "csrf");
    assert!(
        csrf.len() == 64
            && csrf
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
    assert!(
        page.header("Content-Security-Policy")
            .starts_with("default-src 'none'; style-src 'unsafe-inline'; script-src 'sha256-")
    );
    hardened(&page, page_path);
    for path in [
        "/",
        "/g/alpha/",
        "/g/alpha/records.html",
        "/g/alpha/source/evidence.txt",
    ] {
        let response = http(port, "GET", path, &jar, b"").unwrap();
        assert_eq!(response.status, 200, "{path}");
        hardened(&response, path);
    }
    let cli = run(
        &[
            program().to_str().unwrap(),
            "ui",
            "request",
            "GET",
            page_path,
            tree.to_str().unwrap(),
            "--token",
            &csrf,
        ],
        &work.0,
        &tmp,
    );
    let (cli_head, cli_body) = cli.split_at(cli.windows(2).position(|w| w == b"\n\n").unwrap());
    assert_eq!(
        page.body,
        cli_body[2..],
        "socket GET body = `ckc ui request GET` body"
    );
    for key in [
        "Content-Type",
        "Content-Security-Policy",
        "X-Content-Type-Options",
        "Referrer-Policy",
        "Cache-Control",
    ] {
        let line = format!("{key}: {}", page.header(key));
        assert!(contains(cli_head, line.as_bytes()), "{key}");
    }

    let guidelines = tree.join("guidelines");
    let before = inventory(&guidelines);
    let foreign = http(
        port,
        "GET",
        page_path,
        &[("Host", "foreign.invalid"), ("Cookie", cookie.as_str())],
        b"",
    )
    .unwrap();
    assert_eq!(foreign.status, 403);
    assert!(contains(&foreign.body, b"ui: request: host not allowed"));
    hardened(&foreign, "foreign Host 403");
    assert!(
        inventory(&guidelines) == before,
        "a refused request writes nothing"
    );

    let origin = format!("http://127.0.0.1:{port}");
    let post_headers = [
        ("Content-Type", "application/x-www-form-urlencoded"),
        ("Origin", origin.as_str()),
        ("Cookie", cookie.as_str()),
    ];
    let hidden = |body: &[u8]| {
        vec![
            ("review_sha256", field(body, "review_sha256")),
            ("ledger_sha256", field(body, "ledger_sha256")),
            ("csrf", field(body, "csrf")),
            ("commit", field(body, "commit")),
        ]
    };
    // A second reviewer has another document of the guideline open meanwhile.
    let other_path = "/g/alpha/doc/a-2.html";
    let other = http(port, "GET", other_path, &jar, b"").unwrap();
    let body = form(&hidden(&page.body), "socket reviewer");
    let accepted = http(port, "POST", page_path, &post_headers, body.as_bytes()).unwrap();
    assert_eq!(
        (accepted.status, accepted.header("Location")),
        (303, page_path)
    );
    hardened(&accepted, "decision 303");
    let ledger = guidelines.join("alpha/audit/adjudication.tsv");
    let after = fs::read(&ledger).unwrap();
    let rows = |b: &[u8]| -> Vec<Vec<u8>> {
        b.split(|&c| c == b'\n')
            .filter(|r| !r.is_empty() && !r.starts_with(b"#"))
            .map(<[u8]>::to_vec)
            .collect()
    };
    let old = before
        .iter()
        .find(|(p, _)| p.ends_with("alpha/audit/adjudication.tsv"))
        .map_or(Vec::new(), |(_, b)| rows(b));
    let new: Vec<Vec<u8>> = rows(&after)
        .into_iter()
        .filter(|r| !old.contains(r))
        .collect();
    assert_eq!(new.len(), 1, "one appended ledger row");
    let row: Vec<String> = String::from_utf8(new[0].clone())
        .unwrap()
        .split('\t')
        .map(str::to_owned)
        .collect();
    assert_eq!(row.len(), 7);
    assert_eq!(
        [&row[0], &row[1], &row[2], &row[3], &row[4], &row[6]],
        [
            "a-10",
            &hidden(&page.body)[0].1,
            &revision,
            "approved",
            "socket reviewer",
            "socket decision"
        ]
    );
    assert!(
        old.iter().all(|r| rows(&after).contains(r)),
        "earlier rows kept"
    );
    let replay = run(
        &[
            program().to_str().unwrap(),
            "ui",
            "request",
            "POST",
            page_path,
            oracle.to_str().unwrap(),
            "--body",
            &body,
            "--token",
            &csrf,
            "--now",
            &row[5],
        ],
        &work.0,
        &tmp,
    );
    assert!(replay.starts_with(b"HTTP 303\n"));
    assert_eq!(
        after,
        fs::read(oracle.join("guidelines/alpha/audit/adjudication.tsv")).unwrap(),
        "socket ledger = CLI ledger"
    );

    // The other page is still good: its document got no decision since (contract pdl).
    let body_other = form(&hidden(&other.body), "second reviewer");
    let accepted = http(
        port,
        "POST",
        other_path,
        &post_headers,
        body_other.as_bytes(),
    )
    .unwrap();
    assert_eq!(
        (accepted.status, accepted.header("Location")),
        (303, other_path)
    );
    let both = rows(&fs::read(&ledger).unwrap());
    assert_eq!(both.len(), rows(&after).len() + 1);
    assert!(rows(&after).iter().all(|r| both.contains(r)));
    let before_stale = inventory(&guidelines);
    assert_eq!(
        http(port, "POST", page_path, &post_headers, body.as_bytes())
            .unwrap()
            .status,
        409
    );
    assert!(
        inventory(&guidelines) == before_stale,
        "a stale POST writes nothing"
    );

    // Hold the ledger lock until a POST waits for it, record another decision on its document,
    // release: the POST judges by that ledger, refuses + keeps those bytes.
    let fresh = hidden(&http(port, "GET", page_path, &jar, b"").unwrap().body);
    let audit = guidelines.join("alpha/audit");
    let lock_path = audit.join(".adjudication.lock");
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .unwrap();
    lock.lock().unwrap();
    let racing = std::thread::spawn({
        let body = form(&fresh, "racing reviewer");
        let origin = origin.clone();
        let cookie = cookie.clone();
        move || {
            let headers = [
                ("Content-Type", "application/x-www-form-urlencoded"),
                ("Origin", origin.as_str()),
                ("Cookie", cookie.as_str()),
            ];
            http(port, "POST", page_path, &headers, body.as_bytes()).unwrap()
        }
    });
    let ino = lock.metadata().unwrap().ino();
    let deadline = Instant::now() + Duration::from_secs(120);
    while !locks::waits_on(server.0.id(), ino) {
        assert!(
            !racing.is_finished(),
            "the POST must wait for the held lock"
        );
        assert!(Instant::now() < deadline, "the POST reaches the lock");
        std::thread::sleep(Duration::from_millis(20));
    }
    let current = fs::read_to_string(&ledger).unwrap();
    let mine = current
        .lines()
        .find(|l| l.contains("\tsocket reviewer\t"))
        .unwrap();
    let winning = current.replace(
        &format!("{mine}\n"),
        &format!(
            "{mine}\n{}\n",
            mine.replace("socket reviewer", "race winner")
        ),
    );
    fs::write(audit.join(".winner"), &winning).unwrap();
    fs::rename(audit.join(".winner"), &ledger).unwrap();
    lock.unlock().unwrap();
    drop(lock);
    let refused = racing.join().unwrap();
    assert_eq!(refused.status, 409);
    assert!(contains(&refused.body, b"ui: verdict: ledger changed"));
    assert_eq!(
        fs::read(&ledger).unwrap(),
        winning.as_bytes(),
        "CAS refusal keeps the concurrent bytes"
    );
    let leftovers: Vec<String> = fs::read_dir(&audit)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(".adjudication"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "candidate + lock cleanup: {leftovers:?}"
    );
    assert_eq!(fs::read(&stderr_path).unwrap(), b"", "server stderr");

    drop(server);
    assert!(
        TcpStream::connect(("127.0.0.1", port)).is_err(),
        "port released after stop"
    );
}

// Copy that merely spells a resource attribute (`src=`) is text, not a resource:
// `ckc ui check` stays green (M5.5 resource-copy probe: README text; README +
// ledger reviewer field).
#[test]
fn resource_attribute_text_in_copy_passes_ui_check() {
    for (label, fixture) in [("text", "basic"), ("attribute", "verdicts")] {
        let work = Scratch(root().join(format!(
            "rust/target/ui-resource/{}-{label}",
            std::process::id()
        )));
        let _ = fs::remove_dir_all(&work.0);
        let tree = work.0.join("tree");
        copy_tree(
            &root().join(format!("tests/ui/green/{fixture}/tree")),
            &tree,
        );
        fs::write(
            tree.join("guidelines/alpha/README.md"),
            "# Source attribute src=local\n",
        )
        .unwrap();
        if label == "attribute" {
            let path = tree.join("guidelines/alpha/audit/adjudication.tsv");
            let rows: Vec<String> = fs::read_to_string(&path)
                .unwrap()
                .lines()
                .map(|row| {
                    let mut f: Vec<&str> = row.split('\t').collect();
                    if f.len() == 7 && !row.starts_with('#') {
                        f[4] = "src=local";
                    }
                    f.join("\t")
                })
                .collect();
            fs::write(&path, rows.join("\n") + "\n").unwrap();
        }
        let out = Command::new(program())
            .args(["ui", "check", tree.to_str().unwrap()])
            .current_dir(root())
            .env("TMPDIR", &work.0)
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{label}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stderr.is_empty(), "{label}: stderr");
    }
}

// The browser receives the session from a private file the server writes; the
// opener's argv carries that path alone, never the secret; Enter reopens.
#[test]
fn opener_receives_a_private_file_never_the_secret() {
    use std::os::unix::fs::PermissionsExt;
    let (work, tree, tmp) = fixture("opener");
    let args = work.0.join("opener.args");
    let opener = work.0.join("opener.sh");
    fs::write(
        &opener,
        format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\n", args.display()),
    )
    .unwrap();
    fs::set_permissions(&opener, fs::Permissions::from_mode(0o755)).unwrap();
    for (label, runtime_mode) in [
        ("private runtime dir", 0o700),
        ("shared runtime dir", 0o755),
    ] {
        let _ = fs::remove_file(&args);
        let run_dir = work.0.join(format!("run-{runtime_mode:o}"));
        fs::create_dir_all(&run_dir).unwrap();
        fs::set_permissions(&run_dir, fs::Permissions::from_mode(runtime_mode)).unwrap();
        let port = free_port();
        let stdout_path = work.0.join(format!("opener-{runtime_mode:o}.stdout"));
        let mut server = Server(
            serve(port, &tree, &work.0, &tmp, &run_dir)
                .env("BROWSER", &opener)
                .stdin(Stdio::piped())
                .stdout(File::create(&stdout_path).unwrap())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let deadline = Instant::now() + Duration::from_secs(120);
        let opened = "ui: the review site is open in your browser. Press Enter to open it again. Press Ctrl+C to stop.";
        while fs::read_to_string(&stdout_path)
            .unwrap_or_default()
            .matches(opened)
            .count()
            < 1
        {
            assert!(Instant::now() < deadline, "{label}: opened line");
            std::thread::sleep(Duration::from_millis(50));
        }
        let lines = fs::read_to_string(&args).unwrap();
        let path = PathBuf::from(lines.trim_end());
        assert_eq!(lines.lines().count(), 1, "{label}: one argument: {lines}");
        let page = fs::read_to_string(&path).unwrap();
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600, "{label}: file mode");
        assert_eq!(mode(path.parent().unwrap()), 0o700, "{label}: dir mode");
        if runtime_mode == 0o700 {
            assert_eq!(path, run_dir.join(format!("ckc-ui-{port}.html")), "{label}");
        } else {
            assert!(
                path.starts_with(&tmp),
                "{label}: temp-dir fallback {path:?}"
            );
        }
        let key = "content=\"0; url=";
        let start = page.find(key).unwrap() + key.len();
        let address = &page[start..start + page[start..].find('"').unwrap()];
        let session = address
            .strip_prefix(&format!("http://127.0.0.1:{port}/session/"))
            .unwrap();
        assert!(!lines.contains(session), "{label}: secret in argv");
        assert!(
            !fs::read_to_string(&stdout_path).unwrap().contains(session),
            "{label}: secret on stdout"
        );
        let entered = http(port, "GET", &format!("/session/{session}"), &[], b"").unwrap();
        assert_eq!(entered.status, 303, "{label}: sign-in");
        server.0.stdin.as_mut().unwrap().write_all(b"\n").unwrap();
        let deadline = Instant::now() + Duration::from_secs(120);
        while fs::read_to_string(&args).unwrap().lines().count() < 2 {
            assert!(Instant::now() < deadline, "{label}: Enter reopens");
            std::thread::sleep(Duration::from_millis(50));
        }
        drop(server);
    }
}

// Guards that read the request alone answer before the snapshot: a corpus
// whose committed tree cannot be extracted still yields their pages.
#[test]
fn gate_answers_before_the_snapshot() {
    let (work, tree, tmp) = fixture("gate");
    std::os::unix::fs::symlink("README.md", tree.join("guidelines/alpha/link.md")).unwrap();
    run(&["git", "add", "-A"], &tree, &tmp);
    run(&["git", "commit", "-q", "-m", "symlink"], &tree, &tmp);
    let request = |extra: &[&str]| {
        let mut argv = vec![
            program().to_str().unwrap().to_owned(),
            "ui".into(),
            "request".into(),
            "GET".into(),
            "/".into(),
            tree.to_str().unwrap().to_owned(),
        ];
        argv.extend(extra.iter().map(|s| (*s).to_owned()));
        let out = Command::new(&argv[0])
            .args(&argv[1..])
            .current_dir(&work.0)
            .envs(GIT_ENV)
            .env("TMPDIR", &tmp)
            .output()
            .unwrap();
        (out.status.code(), out.stdout)
    };
    let (rc, out) = request(&[]);
    assert_eq!(rc, Some(0));
    assert!(out.starts_with(b"HTTP 500\n"), "snapshot failure control");
    let (rc, out) = request(&["--header", "Host:foreign.invalid"]);
    assert_eq!(rc, Some(0));
    assert!(
        out.starts_with(b"HTTP 403\n"),
        "Host refusal before the snapshot"
    );
    assert!(contains(&out, b"ui: request: host not allowed"));
    let session = "a".repeat(64);
    let (rc, out) = request(&["--session", &session]);
    assert_eq!(rc, Some(0), "--session accepted");
    assert!(
        out.starts_with(b"HTTP 403\n"),
        "session refusal before the snapshot"
    );
    assert!(contains(&out, b"ui: request: no review session"));
    let cookie = format!("Cookie:ckc-session-8377={session}");
    let (rc, out) = request(&["--session", &session, "--header", &cookie]);
    assert_eq!(rc, Some(0));
    assert!(out.starts_with(b"HTTP 500\n"), "the cookie passes the gate");
}

// A "Server error" page names no cause: the terminal of its server does.
#[test]
fn a_server_error_names_its_cause_in_the_terminal() {
    let (work, tree, tmp) = fixture("cause");
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let [stdout_path, stderr_path] = ["cause.stdout", "cause.stderr"].map(|p| work.0.join(p));
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(File::create(&stderr_path).unwrap())
            .spawn()
            .unwrap(),
    );
    let signin = printed_address(&stdout_path, port);
    let cookie = format!("ckc-session-{port}={}", signin.rsplit('/').next().unwrap());
    let path = "/g/alpha/doc/a-10.html";
    let jar = [("Cookie", cookie.as_str())];
    let page = http(port, "GET", path, &jar, b"").unwrap();
    // The text changes while the page is open, its review manifest does not: the decision's answer
    // comes from the kernel, the next page's from the shell.
    let ace = tree.join("guidelines/alpha/ace/a-10.ace");
    let text = fs::read_to_string(&ace).unwrap();
    fs::write(&ace, text + "A dog runs.\n").unwrap();
    run(&["git", "commit", "-qam", "text"], &tree, &tmp);
    let hidden = ["review_sha256", "ledger_sha256", "csrf", "commit"];
    let body = form(&hidden.map(|name| (name, field(&page.body, name))), "r");
    let origin = format!("http://127.0.0.1:{port}");
    let post = [
        ("Content-Type", "application/x-www-form-urlencoded"),
        ("Origin", origin.as_str()),
        ("Cookie", cookie.as_str()),
    ];
    let decided = http(port, "POST", path, &post, body.as_bytes()).unwrap();
    std::os::unix::fs::symlink("README.md", tree.join("guidelines/alpha/link.md")).unwrap();
    run(&["git", "add", "guidelines"], &tree, &tmp);
    run(&["git", "commit", "-q", "-m", "symlink"], &tree, &tmp);
    let index = http(port, "GET", "/", &jar, b"").unwrap();
    assert_eq!([decided.status, index.status], [500, 500]);
    assert_eq!(
        fs::read_to_string(&stderr_path).unwrap(),
        "ui: digest mismatch: a_10 ace\nui: corpus: cannot read the committed guideline files\n"
    );
}

// A body past the cap is never read: the decision is refused at once.
#[test]
fn oversized_body_is_refused_unread() {
    let (work, tree, tmp) = fixture("cap");
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("cap.stdout");
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let signin = printed_address(&stdout_path, port);
    let cookie = format!("ckc-session-{port}={}", signin.rsplit('/').next().unwrap());
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let head = format!(
        "POST /g/alpha/doc/a-10.html HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\nContent-Type: application/x-www-form-urlencoded\r\nCookie: {cookie}\r\nContent-Length: 65537\r\n\r\n"
    );
    stream.write_all(head.as_bytes()).unwrap();
    let start = Instant::now();
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .expect("answer without waiting for the body");
    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(
        raw.starts_with(b"HTTP/1.0 400 "),
        "{}",
        String::from_utf8_lossy(&raw)
    );
    assert!(contains(&raw, b"ui: verdict: missing body"));
}

// One deadline per connection: a client stalled mid-headers is cut, and the
// next client is served within it.
#[test]
fn stalled_client_is_cut_at_the_deadline() {
    let (work, tree, tmp) = fixture("deadline");
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("deadline.stdout");
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    printed_address(&stdout_path, port);
    let mut stalled = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stalled.write_all(b"GET / HTTP/1.1\r\n").unwrap();
    let start = Instant::now();
    let cut = Duration::from_secs(12);
    std::thread::sleep(Duration::from_millis(500));
    let next = http(port, "GET", "/", &[], b"").unwrap();
    assert_eq!(next.status, 403);
    let left = cut.checked_sub(start.elapsed());
    let left = left.expect("the next client was served within the stalled one's deadline");
    // Its own connection ends: the read reaches the end of the stream, not the timeout.
    stalled.set_read_timeout(Some(left)).unwrap();
    let mut rest = Vec::new();
    stalled
        .read_to_end(&mut rest)
        .expect("the stalled client is cut within 12 s");
    assert!(start.elapsed() < cut);
    assert!(rest.is_empty() || rest.starts_with(b"HTTP/1.0 400 "));
}

// Connections run concurrently up to a cap: eight clients stalled mid-request
// leave a signed-in page request answered within a second.
#[test]
fn stalled_clients_leave_a_request_answered_at_once() {
    let (work, tree, tmp) = fixture("concurrent");
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("concurrent.stdout");
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let signin = printed_address(&stdout_path, port);
    let cookie = format!("ckc-session-{port}={}", signin.rsplit('/').next().unwrap());
    let page = |what: &str| {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let request = format!(
            "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).unwrap();
        let start = Instant::now();
        let mut raw = Vec::new();
        stream
            .read_to_end(&mut raw)
            .unwrap_or_else(|e| panic!("{what}: no answer within 3 s ({e})"));
        assert!(
            raw.starts_with(b"HTTP/1.0 200 "),
            "{what}: {}",
            String::from_utf8_lossy(&raw)
        );
        start.elapsed()
    };
    // The first page builds the process-wide chrome once; the timed one waits on nothing else.
    page("warm-up");
    let stalled: Vec<TcpStream> = (0..8)
        .map(|_| {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.write_all(b"GET / HTTP/1.1\r\n").unwrap();
            s
        })
        .collect();
    std::thread::sleep(Duration::from_millis(500));
    let waited = page("behind 8 stalled clients");
    assert!(
        waited < Duration::from_secs(1),
        "a page waited {waited:?} behind 8 stalled clients"
    );
    drop(stalled);
}

// One signed-in page request, timed from its connect; no answer within 3 s fails.
fn timed_page(port: u16, cookie: &str, what: &str) -> Duration {
    let start = Instant::now();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let request = format!(
        "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .unwrap_or_else(|e| panic!("{what}: no answer within 3 s ({e})"));
    assert!(
        raw.starts_with(b"HTTP/1.0 200 "),
        "{what}: {}",
        String::from_utf8_lossy(&raw)
    );
    start.elapsed()
}

// Past the cap a newcomer takes the slot of the connection that has been idle
// the longest, once it has been idle for 50 ms (contract sec2 F4): 40 clients
// that connect and send nothing leave a signed-in page answered at once; the
// first of them is closed without an answer, the last one keeps its connection.
// Firing: each silent client held its slot until its deadline → no answer
// within 3 s (measured: 11 s).
#[test]
fn idle_clients_past_the_cap_leave_a_request_answered_at_once() {
    let (work, tree, tmp) = fixture("idle");
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("idle.stdout");
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let signin = printed_address(&stdout_path, port);
    let cookie = format!("ckc-session-{port}={}", signin.rsplit('/').next().unwrap());
    timed_page(port, &cookie, "warm-up");
    let idle: Vec<TcpStream> = (0..40)
        .map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap())
        .collect();
    std::thread::sleep(Duration::from_millis(500));
    let waited = timed_page(port, &cookie, "behind 40 idle clients");
    assert!(
        waited < Duration::from_secs(1),
        "a page waited {waited:?} behind 40 idle clients"
    );
    let mut rest = Vec::new();
    let mut first = &idle[0];
    first
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();
    first
        .read_to_end(&mut rest)
        .expect("the longest-idle client is closed");
    assert!(rest.is_empty(), "{}", String::from_utf8_lossy(&rest));
    let mut last = &idle[39];
    last.set_read_timeout(Some(Duration::from_millis(300)))
        .unwrap();
    let kept = last.read(&mut [0; 1]).unwrap_err().kind();
    assert!(
        matches!(
            kept,
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
        ),
        "the newest idle client lost its connection: {kept:?}"
    );
}

// A connection in its lingering close owes nothing more: 120 clients that send
// a whole request without a session and then neither read nor close leave a
// signed-in page answered at once, and a client dropped in that state still
// holds its whole answer (20 of them may hold none: on a loaded host a newcomer
// can take the slot of a request that its thread had not read within 50 ms).
// Firing: each held its slot for the 1 s drain → the page waited 3 s.
#[test]
fn lingering_clients_past_the_cap_leave_a_request_answered_at_once() {
    let (work, tree, tmp) = fixture("lingering");
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("lingering.stdout");
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let signin = printed_address(&stdout_path, port);
    let cookie = format!("ckc-session-{port}={}", signin.rsplit('/').next().unwrap());
    timed_page(port, &cookie, "warm-up");
    let request = format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    let held: Vec<TcpStream> = (0..120)
        .map(|_| {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.write_all(request.as_bytes()).unwrap();
            s
        })
        .collect();
    let waited = timed_page(port, &cookie, "behind 120 lingering clients");
    assert!(
        waited < Duration::from_millis(1500),
        "a page waited {waited:?} behind 120 lingering clients"
    );
    let mut whole = 0;
    for mut client in &held {
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut answer = Vec::new();
        client
            .read_to_end(&mut answer)
            .expect("each lingering client is closed");
        if answer.is_empty() {
            continue;
        }
        let split = answer
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("header end");
        let head = String::from_utf8_lossy(&answer[..split]);
        assert!(head.starts_with("HTTP/1.0 403 "), "{head}");
        let length: usize = head
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length: "))
            .expect("Content-Length")
            .parse()
            .unwrap();
        assert_eq!(answer.len() - split - 4, length, "{head}");
        whole += 1;
    }
    assert!(
        whole >= 100,
        "{whole} of 120 lingering clients hold their whole answer"
    );
}

// A refused POST whose body the gate never read must still deliver its whole
// answer: closing with unread bytes would reset the connection instead.
#[test]
fn refused_body_still_gets_the_whole_answer() {
    let (work, tree, tmp) = fixture("linger");
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("linger.stdout");
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    printed_address(&stdout_path, port);
    let origin = format!("http://127.0.0.1:{port}");
    let stale = format!("ckc-session-{port}={}", "0".repeat(64));
    let body = vec![b'a'; 60 * 1024];
    for attempt in 0..20 {
        let response = http(
            port,
            "POST",
            "/g/alpha/doc/a-10.html",
            &[
                ("Content-Type", "application/x-www-form-urlencoded"),
                ("Origin", origin.as_str()),
                ("Cookie", stale.as_str()),
            ],
            &body,
        )
        .unwrap_or_else(|e| panic!("attempt {attempt}: {e}"));
        assert_eq!(response.status, 403, "attempt {attempt}");
        assert!(
            response.body.ends_with(b"</html>\n"),
            "attempt {attempt}: truncated"
        );
        assert_eq!(
            response.body.len(),
            response.header("Content-Length").parse::<usize>().unwrap(),
            "attempt {attempt}"
        );
    }
}

// A request the parser cannot read gets the shared response headers too (CSP
// `hardened`, nosniff, no-store), like every other answer.
#[test]
fn unreadable_request_answer_is_hardened() {
    let (work, tree, tmp) = fixture("bad-request");
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("bad-request.stdout");
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    printed_address(&stdout_path, port);
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream.write_all(b"GET / HTTP/9.9\r\n\r\n").unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("header end");
    let head = String::from_utf8(raw[..split].to_vec()).unwrap();
    let mut lines = head.split("\r\n");
    assert!(lines.next().unwrap().starts_with("HTTP/1.0 400 "), "{head}");
    let response = Response {
        status: 400,
        headers: lines
            .map(|l| {
                let (k, v) = l.split_once(": ").unwrap();
                (k.to_owned(), v.to_owned())
            })
            .collect(),
        body: raw[split + 4..].to_vec(),
    };
    hardened(&response, "unreadable request 400");
    assert_eq!(response.header("X-Content-Type-Options"), "nosniff");
    assert_eq!(response.header("Cache-Control"), "no-store");
    assert!(response.body.is_empty());
}

// Each connection runs on its own thread, and a page load runs the alignment check of the
// HEAD snapshot, which recurses once per character of a table: a 40,000-character table
// needs more than the 2 MiB a spawned thread gets by default (seen: abort, stack overflow).
#[test]
fn a_long_alignment_table_loads_on_a_connection_thread() {
    let (work, tree, tmp) = fixture("long-align");
    let align = tree.join("guidelines/alpha/align");
    fs::create_dir_all(&align).unwrap();
    fs::write(align.join("a-2.tsv"), "0\tace\t0\tx\n".repeat(4000)).unwrap();
    run(&["git", "add", "-A"], &tree, &tmp);
    run(&["git", "commit", "-q", "-m", "long table"], &tree, &tmp);
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("long-align.stdout");
    let _server = Server(
        serve(port, &tree, &work.0, &tmp, &run_dir)
            .stdout(File::create(&stdout_path).unwrap())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let signin = printed_address(&stdout_path, port);
    let cookie = format!("ckc-session-{port}={}", signin.rsplit('/').next().unwrap());
    for (what, path) in [("first page", "/"), ("second page", "/g/alpha/index.html")] {
        let mut stream = TcpStream::connect(("127.0.0.1", port))
            .unwrap_or_else(|e| panic!("{what}: the server is gone ({e})"));
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nCookie: {cookie}\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut raw = Vec::new();
        let read = stream.read_to_end(&mut raw);
        read.unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(
            raw.starts_with(b"HTTP/1.0 200 "),
            "{what}: {}",
            String::from_utf8_lossy(&raw[..raw.len().min(200)])
        );
    }
}

// A server over the fixture, in a process allowed that many files, + a signed-in client's cookie.
fn signed_in(name: &str, files: u32) -> (Scratch, Server, u16, String) {
    let (work, tree, tmp) = fixture(name);
    let run_dir = private_dir(&work.0.join("run"));
    let port = free_port();
    let stdout_path = work.0.join("serve.stdout");
    let plain = serve(port, &tree, &work.0, &tmp, &run_dir);
    let mut limited = Command::new("sh");
    limited
        .args(["-c", &format!("ulimit -n {files}; exec \"$0\" \"$@\"")])
        .arg(plain.get_program())
        .args(plain.get_args())
        .current_dir(plain.get_current_dir().unwrap())
        .stdin(Stdio::null())
        .stdout(File::create(&stdout_path).unwrap())
        .stderr(Stdio::null());
    for (key, value) in plain.get_envs() {
        match value {
            Some(value) => limited.env(key, value),
            None => limited.env_remove(key),
        };
    }
    let server = Server(limited.spawn().unwrap());
    let signin = printed_address(&stdout_path, port);
    let cookie = format!("ckc-session-{port}={}", signin.rsplit('/').next().unwrap());
    timed_page(port, &cookie, "warm-up");
    (work, server, port, cookie)
}

// The two tests that hold hundreds of connections in this process take turns: its limit can be 1,024 files.
static MANY_FILES: std::sync::Mutex<()> = std::sync::Mutex::new(());

// Contract evl E1: 1,000 connections a second, each silent and held open for 400 ms, fill the kernel's
// accept queue (128) of a server that takes fewer, and a connect it drops waits 1 s for its retry.
#[test]
fn a_flood_leaves_every_connect_and_page_under_a_second() {
    let _turn = MANY_FILES.lock();
    let (_work, _server, port, cookie) = signed_in("flood", 1024);
    let start = Instant::now();
    let floods: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(move || {
                let mut open = std::collections::VecDeque::new();
                let mut slowest = Duration::ZERO;
                for step in 0..125 {
                    let due = start + Duration::from_millis(8 * step);
                    std::thread::sleep(due.saturating_duration_since(Instant::now()));
                    let began = Instant::now();
                    open.push_back(TcpStream::connect(("127.0.0.1", port)).unwrap());
                    slowest = slowest.max(began.elapsed());
                    if open.len() > 50 {
                        open.pop_front();
                    }
                }
                slowest
            })
        })
        .collect();
    std::thread::sleep(Duration::from_millis(600));
    let waited = timed_page(port, &cookie, "in the flood");
    let slowest = floods.into_iter().map(|f| f.join().unwrap()).max().unwrap();
    assert!(
        slowest < Duration::from_secs(1) && waited < Duration::from_secs(1),
        "slowest connect {slowest:?}, page {waited:?}"
    );
}

// Contract evl E2: the head is read as a whole, however its client sends it.
#[test]
fn a_head_that_comes_in_pieces_gets_its_page() {
    let (_work, _server, port, cookie) = signed_in("pieces", 1024);
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_nodelay(true).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    let request = format!(
        "GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-Pad: {}\r\nCookie: {cookie}\r\n\r\n",
        "a".repeat(20_000)
    );
    let (first, rest) = request.split_at(40);
    let (second, third) = rest.split_at(rest.len() - 1);
    for piece in [first, second, third] {
        stream.write_all(piece.as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(100));
    }
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    assert!(
        raw.starts_with(b"HTTP/1.0 200 ") && raw.ends_with(b"</html>\n"),
        "{}",
        String::from_utf8_lossy(&raw[..raw.len().min(200)])
    );
}

// Contract evl E3: a head past 64 KiB is refused while its client still sends it.
#[test]
fn an_endless_head_is_refused_at_its_cap() {
    let (_work, _server, port, _) = signed_in("endless", 1024);
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let head = format!(
        "GET / HTTP/1.1\r\n{}",
        "X-Pad: 0123456789abcdef\r\n".repeat(90)
    );
    stream.write_all(head.as_bytes()).unwrap();
    let field = format!("X-Pad: {}\r\n", "a".repeat(40_000));
    stream.write_all(field.as_bytes()).unwrap();
    stream.write_all(field.as_bytes()).unwrap();
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .expect("refused before the head deadline");
    assert!(raw.starts_with(b"HTTP/1.0 400 "));
}

// Contract evl E4: a server out of files gives up idle connections, never itself, so it takes newcomers.
// Fewer files than its 32 idle connections, so its own cap never makes room.
#[test]
fn a_server_out_of_files_lives_on() {
    let (_work, _server, port, cookie) = signed_in("files", 28);
    let held: Vec<TcpStream> = (0..80)
        .filter_map(|_| TcpStream::connect(("127.0.0.1", port)).ok())
        .collect();
    std::thread::sleep(Duration::from_millis(300));
    let kept = held.iter().filter(|client| silent(client)).count();
    assert!(kept <= 40, "{kept} of 80 connections held by 28 files");
    drop(held);
    timed_page(
        port,
        &cookie,
        "after 80 connections to a server allowed 28 files",
    );
}

// Contract evl E4: with nothing to give up the server ends, where another accept would spin.
#[test]
fn a_server_out_of_files_with_no_connection_ends() {
    let (_work, mut server, port, _) = signed_in("no-files", 1024);
    let pid = server.0.id().to_string();
    let limited = Command::new("prlimit")
        .args(["--pid", &pid, "--nofile=3:3"])
        .status();
    assert!(limited.unwrap().success());
    // The accept that waits already has its file.
    drop(TcpStream::connect(("127.0.0.1", port)).unwrap());
    let end = Instant::now() + Duration::from_secs(5);
    while server.0.try_wait().unwrap().is_none() {
        assert!(Instant::now() < end, "still running");
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Open + without a byte from the server.
fn silent(mut client: &TcpStream) -> bool {
    client.set_nonblocking(true).unwrap();
    let read = client.read(&mut [0; 1]);
    client.set_nonblocking(false).unwrap();
    read.is_err_and(|e| e.kind() == std::io::ErrorKind::WouldBlock)
}

// Contract evl E5: up to the cap no idle connection goes, however many come at once.
#[test]
fn silent_clients_under_the_cap_keep_their_connections() {
    let (_work, _server, port, _) = signed_in("silent", 1024);
    let held: Vec<TcpStream> = (0..20)
        .map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap())
        .collect();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(held.iter().filter(|client| silent(client)).count(), 20);
}

fn posted(port: u16, cookie: &str, origin: &str, length: usize) -> TcpStream {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let head = format!(
        "POST /g/alpha/doc/a-10.html HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {origin}\r\nContent-Type: application/x-www-form-urlencoded\r\nCookie: {cookie}\r\nContent-Length: {length}\r\n\r\n"
    );
    stream.write_all(head.as_bytes()).unwrap();
    stream
}

// Contract evl E2: the body of a decision is read on its thread, whenever its client sends it.
#[test]
fn a_body_that_comes_after_its_head_is_read_whole() {
    let (_work, _server, port, cookie) = signed_in("body", 1024);
    let jar = [("Cookie", cookie.as_str())];
    let page = http(port, "GET", "/g/alpha/doc/a-10.html", &jar, b"").unwrap();
    let hidden = ["review_sha256", "ledger_sha256", "csrf", "commit"];
    let body = form(&hidden.map(|name| (name, field(&page.body, name))), "r")
        .replace("socket+decision", &"long+comment+".repeat(1_000));
    let origin = format!("http://127.0.0.1:{port}");
    let mut stream = posted(port, &cookie, &origin, body.len());
    let (first, rest) = body.split_at(5_000);
    for piece in [first, rest] {
        std::thread::sleep(Duration::from_millis(50));
        stream.write_all(piece.as_bytes()).unwrap();
    }
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();
    assert!(
        raw.starts_with(b"HTTP/1.0 303 "),
        "{}",
        String::from_utf8_lossy(&raw)
    );
}

// A body whose request another site sent is refused without waiting for it.
#[test]
fn a_foreign_body_is_never_waited_for() {
    let (_work, _server, port, cookie) = signed_in("foreign", 1024);
    let mut raw = Vec::new();
    posted(port, &cookie, "http://example.org", 100)
        .read_to_end(&mut raw)
        .expect("answer without waiting for the body");
    assert!(
        raw.starts_with(b"HTTP/1.0 403 "),
        "{}",
        String::from_utf8_lossy(&raw)
    );
}

// Contract evl E6: 32 signed-in requests are answered at a time, the others wait; 512 connections stand
// open in all; each answered one makes room, so the server answers after all of them.
#[test]
fn signed_in_requests_wait_for_a_thread() {
    let _turn = MANY_FILES.lock();
    let (_work, server, port, cookie) = signed_in("threads", 1024);
    let origin = format!("http://127.0.0.1:{port}");
    // Each of them holds its thread: its body never comes.
    let stalled = || posted(port, &cookie, &origin, 10);
    let mut held: Vec<TcpStream> = (0..32).map(|_| stalled()).collect();
    std::thread::sleep(Duration::from_millis(200));
    let mut page = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let request = format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nCookie: {cookie}\r\n\r\n");
    page.write_all(request.as_bytes()).unwrap();
    std::thread::sleep(Duration::from_millis(700));
    assert!(silent(&page), "33 requests answered at a time");
    held.pop();
    page.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let mut raw = Vec::new();
    page.read_to_end(&mut raw).unwrap();
    assert!(raw.starts_with(b"HTTP/1.0 200 "));
    held.extend((0..529).map(|_| stalled()));
    let sockets = || {
        let files = fs::read_dir(format!("/proc/{}/fd", server.0.id())).unwrap();
        let links = files.filter_map(|f| fs::read_link(f.unwrap().path()).ok());
        links
            .filter(|l| l.to_string_lossy().starts_with("socket:"))
            .count()
    };
    let end = Instant::now() + Duration::from_secs(5);
    while sockets() < 513 {
        assert!(Instant::now() < end, "{} sockets", sockets());
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(sockets(), 513, "the listener + 512 connections");
    drop(held);
    let end = Instant::now() + Duration::from_secs(120);
    while sockets() > 1 {
        assert!(Instant::now() < end, "{} sockets", sockets());
        std::thread::sleep(Duration::from_millis(10));
    }
    timed_page(port, &cookie, "after 561 stalled requests");
}

// Contract evl rulings: no wait after a look that found something. A head of 59 KiB takes eight of them.
#[test]
fn a_head_is_read_without_a_wait_between_its_pieces() {
    let (_work, _server, port, _) = signed_in("pace", 1024);
    let _silent = TcpStream::connect(("127.0.0.1", port)).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let pad = format!("X-Pad: {}\r\n", "a".repeat(990)).repeat(59);
    let head = format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{pad}\r\n");
    let least = (0..20).map(|_| {
        std::thread::sleep(Duration::from_millis(30));
        let start = Instant::now();
        let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client.write_all(head.as_bytes()).unwrap();
        let mut raw = Vec::new();
        client.read_to_end(&mut raw).unwrap();
        assert!(raw.starts_with(b"HTTP/1.0 403 "));
        start.elapsed()
    });
    let least = least.min().unwrap();
    assert!(least < Duration::from_millis(40), "{least:?}");
}

// Contract evl E7: the loop waits in the accept while no connection is open, else 10 ms between two looks
// at silent ones.
#[test]
fn a_quiet_server_costs_little() {
    let (_work, server, port, _) = signed_in("quiet", 1024);
    let process =
        |file: &str| fs::read_to_string(format!("/proc/{}/{file}", server.0.id())).unwrap();
    // The loop's waits + the CPU time of the process in 10 ms.
    let spent = || {
        let status = process("status");
        let waits = status
            .lines()
            .find_map(|l| l.strip_prefix("voluntary_ctxt_switches:"));
        let stat = process("stat");
        let ticks = stat
            .rsplit(')')
            .next()
            .unwrap()
            .split_whitespace()
            .skip(11)
            .take(2);
        (
            waits.unwrap().trim().parse::<u64>().unwrap(),
            ticks.map(|t| t.parse::<u64>().unwrap()).sum::<u64>(),
        )
    };
    let during = |time: u64| {
        let before = spent();
        std::thread::sleep(Duration::from_millis(time));
        let after = spent();
        (after.0 - before.0, after.1 - before.1)
    };
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(during(300).0, 0, "waits without a connection");
    let _client = TcpStream::connect(("127.0.0.1", port)).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let (waits, ticks) = during(1_000);
    assert!(
        waits < 500 && ticks < 20,
        "{waits} waits, {ticks} ticks a second"
    );
}

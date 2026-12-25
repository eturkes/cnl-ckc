use super::chrome;
use super::common::*;
use super::corpus::Corpus;
use super::{fresh, intake};
use ckc_kernel::{
    EBundle, EPostDocument, EPostGuideline, EPostOutcome, EPostState, ERequest, EResponse, ESrc,
};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) struct Config {
    pub port: u16,
    pub token: Vec<u8>,
    pub session: Vec<u8>,
    pub now: Vec<u8>,
    pub commit: Option<Vec<u8>>,
    pub fault: bool,
}
impl Config {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            token: Vec::new(),
            session: Vec::new(),
            now: Vec::new(),
            commit: None,
            fault: false,
        }
    }
}
pub(super) struct Arguments {
    pub root: PathBuf,
    pub request: ERequest,
    pub config: Config,
}
pub(super) struct Response {
    pub status: u16,
    pub body: Vec<u8>,
    pub media: &'static str,
    allow: Vec<u8>,
    location: Vec<u8>,
    set_cookie: Vec<u8>,
    /// What a "Server error" page leaves out: the server's terminal names it.
    pub cause: String,
}
impl Response {
    fn page(body: Vec<u8>) -> Self {
        Self {
            status: 200,
            body,
            media: "text/html; charset=utf-8",
            allow: Vec::new(),
            location: Vec::new(),
            set_cookie: Vec::new(),
            cause: String::new(),
        }
    }
    // A request the parser could not read: an empty 400 under the shared headers.
    pub fn unreadable() -> Self {
        Self {
            status: 400,
            media: "text/plain; charset=utf-8",
            ..Self::page(Vec::new())
        }
    }
    pub fn headers(&self) -> Result<Vec<(&'static str, String)>> {
        let mut headers = vec![
            ("Content-Type", self.media.to_owned()),
            ("Content-Security-Policy", chrome::canonical()?.csp.clone()),
            ("X-Content-Type-Options", "nosniff".to_owned()),
            // `no-referrer` makes a browser post the decision form with `Origin: null` (Fetch, "append a
            // request `Origin` header"), which the kernel's guard refuses; no other site gets a referrer.
            ("Referrer-Policy", "same-origin".to_owned()),
            ("Cache-Control", "no-store".to_owned()),
        ];
        if !self.allow.is_empty() {
            headers.push(("Allow", text(&self.allow)));
        }
        if !self.location.is_empty() {
            headers.push(("Location", text(&self.location)));
        }
        if !self.set_cookie.is_empty() {
            headers.push(("Set-Cookie", text(&self.set_cookie)));
        }
        Ok(headers)
    }
    pub fn reason(&self) -> &'static str {
        match self.status {
            200 => "OK",
            303 => "See Other",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            409 => "Conflict",
            _ => "Internal Server Error",
        }
    }
}
impl From<EResponse> for Response {
    fn from(r: EResponse) -> Self {
        // The kernel's own error page holds its cause in its one comment, `_` for each sign but `:` + `.`.
        let page = if r.status == 500 {
            text(&r.body)
        } else {
            Default::default()
        };
        let cause = page
            .split_once("<!-- ")
            .and_then(|(_, t)| t.split_once(" -->"));
        Self {
            cause: cause.map_or_else(String::new, |(c, _)| c.to_owned()),
            status: r.status,
            body: r.body,
            allow: r.allow,
            location: r.location,
            set_cookie: r.set_cookie,
            media: "text/html; charset=utf-8",
        }
    }
}
pub(super) enum Outcome {
    Response(Response),
    Crash,
}

fn kernel_response(req: &ERequest, state: &EPostState) -> Result<Response> {
    match ckc_kernel::contract::ui_post_outcome(req, state) {
        EPostOutcome::Refused(r) => Ok(r.into()),
        _ => Err("ui: response binding did not return a refusal".into()),
    }
}
fn empty_request(method: &[u8], path: &[u8]) -> ERequest {
    ERequest {
        method: method.to_vec(),
        path: path.to_vec(),
        host: b"127.0.0.1:8377".to_vec(),
        origin: None,
        content_type: Vec::new(),
        cookie: None,
        body: None,
    }
}
pub(super) fn server_error(detail: String) -> Result<Response> {
    // Shell I/O errors use the same verified error-page branch as model errors.
    let cause = detail.clone();
    let page = kernel_response(
        &empty_request(b"GET", b"/"),
        &EPostState {
            port: 8377,
            token: Vec::new(),
            session: Vec::new(),
            models: Err(detail.into_bytes()),
            now: Vec::new(),
            commit: Vec::new(),
        },
    )?;
    Ok(Response { cause, ..page })
}
fn not_found() -> Result<Response> {
    kernel_response(
        &empty_request(b"POST", b"/g/x/doc/x.html"),
        &EPostState {
            port: 8377,
            token: Vec::new(),
            session: Vec::new(),
            models: Ok(Vec::new()),
            now: Vec::new(),
            commit: Vec::new(),
        },
    )
}
fn clone_source(src: &ESrc) -> ESrc {
    match src {
        ESrc::Missing => ESrc::Missing,
        ESrc::Bad(n) => ESrc::Bad(*n),
        ESrc::Bytes(b) => ESrc::Bytes(b.clone()),
    }
}
fn route(path: &[u8]) -> Option<(&str, &str)> {
    let p = std::str::from_utf8(path).ok()?.strip_prefix("/g/")?;
    let parts = p.split('/').collect::<Vec<_>>();
    if parts.len() != 3 || parts[0].is_empty() || parts[1] != "doc" {
        return None;
    }
    let id = parts[2].strip_suffix(".html").filter(|s| !s.is_empty())?;
    Some((parts[0], id))
}
// The guideline whose pages the path belongs to (contract rsm D3): None = the site's own pages,
// an unknown page or id included.
fn guideline_of<'a>(corpus: &'a Corpus, path: &[u8]) -> Option<&'a str> {
    let gid = std::str::from_utf8(path)
        .ok()?
        .strip_prefix("/g/")?
        .split_once('/')?
        .0;
    corpus.ids.iter().find(|id| *id == gid).map(String::as_str)
}
// The commit the pages render: `--commit` (fixture seam) ∨ the git snapshot ∨ empty.
fn snapshot(corpus: &Corpus, config: &Config) -> Vec<u8> {
    config
        .commit
        .clone()
        .unwrap_or_else(|| corpus.commit.as_bytes().to_vec())
}
fn review(bundles: &[EBundle], docid: &[u8]) -> Option<Vec<u8>> {
    bundles
        .iter()
        .rev()
        .find(|b| b.docid == docid)
        .map(|b| b.review.clone())
}
// What the guards of a decision on this guideline read.
fn post_model(
    corpus: &Corpus,
    gid: &str,
    loaded: &intake::Loaded,
    req: &ERequest,
    config: &Config,
) -> EPostGuideline {
    let g = loaded.guideline();
    let target = route(&req.path).map(|(_, id)| id.as_bytes());
    let snapshot = snapshot(corpus, config);
    let posted = req
        .body
        .as_deref()
        .and_then(ckc_kernel::contract::ui_posted_commit)
        .filter(|c| !c.is_empty());
    let fresh = fresh::derive(&loaded.stage.dir).map_err(String::into_bytes);
    let documents = g
        .documents
        .iter()
        .zip(&loaded.errors)
        .map(|(d, error)| {
            let at_commit = posted
                .as_ref()
                .filter(|_| target == Some(&d.bundle.docid))
                .and_then(|c| {
                    let digest = if *c == snapshot {
                        fresh
                            .as_ref()
                            .ok()
                            .and_then(|bs| review(bs, &d.bundle.docid))
                    } else {
                        corpus
                            .derive_at(&text(c), gid)
                            .and_then(|bs| review(&bs, &d.bundle.docid))
                    };
                    digest.map(|r| (c.clone(), r))
                });
            EPostDocument {
                docid: d.bundle.docid.clone(),
                render_error: error.as_ref().map(|s| s.as_bytes().to_vec()),
                at_commit,
                decided: d.decided.clone(),
            }
        })
        .collect();
    EPostGuideline {
        gid: g.gid.clone(),
        documents,
        fresh,
        ledger: clone_source(&g.ledger),
        ledger_digest: match &g.ledger {
            ESrc::Bytes(bytes) => digest(bytes),
            _ => b"absent".to_vec(),
        },
    }
}
// The index reads every guideline, one a worker at a time.
fn index(corpus: &Corpus) -> Result<Vec<u8>> {
    let rows = each(&corpus.ids, |_, gid| {
        intake::load(corpus, gid).map(|l| ckc_kernel::contract::ui_index_row(&l.prepared))
    })?
    .into_iter()
    .collect::<Result<Vec<_>>>()?;
    Ok(ckc_kernel::contract::ui_render_index(
        &rows.iter().collect(),
    ))
}
// A page of the site's own: the index, else nothing. A faulty guideline answers before a 404.
fn read_site(corpus: &Corpus, path: &[u8]) -> Result<Response> {
    let page = index(corpus)?;
    if path == b"/" || path == b"/index.html" {
        Ok(Response::page(page))
    } else {
        not_found()
    }
}
// A page of a guideline: `path` past `/g/<gid>/`.
fn read(loaded: &intake::Loaded, path: &str, token: &[u8], commit: &[u8]) -> Result<Response> {
    let (p, g) = (&loaded.prepared, loaded.guideline());
    match path.split_once('/') {
        None => match path {
            "" | "index.html" => Ok(Response::page(ckc_kernel::contract::ui_render_guideline(p))),
            "records.html" => Ok(Response::page(ckc_kernel::contract::ui_render_records(p))),
            _ => not_found(),
        },
        Some(("source", name)) => {
            if !g.source_names.iter().any(|n| n == name.as_bytes()) {
                return not_found();
            }
            let Ok(bytes) = fs::read(loaded.stage.dir.join("source").join(name)) else {
                return not_found();
            };
            let mut response = Response::page(bytes);
            response.media = intake::media_type(name).ok_or("ui: source media type missing")?;
            Ok(response)
        }
        Some(("doc", file)) => {
            let Some(at) = file.strip_suffix(".html").and_then(|id| {
                g.documents
                    .iter()
                    .position(|d| d.bundle.docid == id.as_bytes())
            }) else {
                return not_found();
            };
            match &loaded.errors[at] {
                Some(error) => server_error(error.clone()),
                None => Ok(Response::page(loaded.document_page(at, token, commit))),
            }
        }
        Some(_) => not_found(),
    }
}
pub(super) fn respond(root: &Path, req: &ERequest, config: &Config) -> Result<Outcome> {
    // Host, sign-in, method and session read the request + launch values alone:
    // they answer before any snapshot work (contract sec7).
    if let Some(outcome) = ckc_kernel::contract::ui_gate(req, config.port, &config.session) {
        return gated(outcome);
    }
    // A decision holds its guideline's lock from before it reads HEAD + the ledger until its row is
    // installed (contract pdl D5): writers decide one after the other, each on what the last one left.
    let lock = (req.method == b"POST")
        .then(|| route(&req.path))
        .flatten()
        .filter(|(gid, _)| valid_id(gid))
        .map(|(gid, _)| LedgerLock::acquire(&root.join("guidelines").join(gid).join("audit")));
    let refused = |e: String| server_error(e).map(Outcome::Response);
    let corpus = match Corpus::committed(root) {
        Ok(corpus) => corpus,
        Err(e) => return refused(e),
    };
    let Some(gid) = guideline_of(&corpus, &req.path) else {
        // Past the gate a POST names a document: of no guideline here, the kernel's 404.
        return read_site(&corpus, &req.path)
            .or_else(server_error)
            .map(Outcome::Response);
    };
    let loaded = match intake::load(&corpus, gid) {
        Ok(loaded) => loaded,
        Err(e) => return refused(e),
    };
    let commit = snapshot(&corpus, config);
    if req.method != b"POST" {
        let path = text(&req.path);
        let page = path
            .strip_prefix(&format!("/g/{gid}/"))
            .ok_or("ui: request: route lost its guideline")?;
        return read(&loaded, page, &config.token, &commit).map(Outcome::Response);
    }
    let mut state = EPostState {
        port: config.port,
        token: config.token.clone(),
        session: config.session.clone(),
        models: Ok(vec![post_model(&corpus, gid, &loaded, req, config)]),
        now: if config.now.is_empty() {
            utc_now()?.into_bytes()
        } else {
            config.now.clone()
        },
        commit,
    };
    match ckc_kernel::contract::ui_post_outcome(req, &state) {
        EPostOutcome::Refused(response) => Ok(Outcome::Response(response.into())),
        EPostOutcome::Read => Err("ui: a decision asked for a page".into()),
        EPostOutcome::Prepared {
            candidate,
            expected_ledger,
            response,
        } => match lock {
            Some(Err(e)) => refused(e),
            _ => install(
                &corpus,
                req,
                config,
                &mut state,
                &candidate,
                &expected_ledger,
                response,
            ),
        },
    }
}
pub(super) fn gated(outcome: EPostOutcome) -> Result<Outcome> {
    match outcome {
        EPostOutcome::Refused(response) => Ok(Outcome::Response(response.into())),
        _ => Err("ui: gate returned a write".into()),
    }
}
struct Candidate {
    path: PathBuf,
    remove: bool,
}
impl Drop for Candidate {
    fn drop(&mut self) {
        if self.remove {
            let _ = fs::remove_file(&self.path);
        }
    }
}
fn candidate_file(audit: &Path, bytes: &[u8]) -> Result<Candidate> {
    for _ in 0..32 {
        let nonce = random_hex(12).map_err(|_| "ui: verdict: ledger write failed")?;
        let path = audit.join(format!(".adjudication.tsv.{nonce}"));
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err("ui: verdict: ledger write failed".into()),
        };
        let candidate = Candidate { path, remove: true };
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .and_then(|()| file.set_permissions(fs::Permissions::from_mode(0o644)))
            .map_err(|_| "ui: verdict: ledger write failed")?;
        return Ok(candidate);
    }
    Err("ui: verdict: ledger write failed".into())
}
struct LedgerLock {
    path: PathBuf,
    file: File,
}
impl LedgerLock {
    // A holder unlinks the path before it unlocks, so a waiter can wake on an
    // orphaned inode while a newcomer locks a fresh file at the path: the lock
    // counts only once the path still names the locked inode. Each failed
    // check follows another holder's completed release.
    fn acquire(audit: &Path) -> Result<Self> {
        let path = audit.join(".adjudication.lock");
        for _ in 0..64 {
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .mode(0o600)
                .open(&path)
                .map_err(|_| "ui: verdict: ledger write failed")?;
            file.lock()
                .map_err(|_| "ui: verdict: ledger write failed")?;
            let held = file
                .metadata()
                .map_err(|_| "ui: verdict: ledger write failed")?;
            match fs::metadata(&path) {
                Ok(named) if named.dev() == held.dev() && named.ino() == held.ino() => {
                    return Ok(Self { path, file });
                }
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err("ui: verdict: ledger write failed".into()),
            }
        }
        Err("ui: verdict: ledger write failed".into())
    }
}
impl Drop for LedgerLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        let _ = self.file.unlock();
    }
}
fn install(
    corpus: &Corpus,
    req: &ERequest,
    config: &Config,
    state: &mut EPostState,
    bytes: &[u8],
    expected: &[u8],
    response: EResponse,
) -> Result<Outcome> {
    let (gid, _) = route(&req.path).ok_or("ui: prepared response has no document route")?;
    let audit = corpus.root.join("guidelines").join(gid).join("audit");
    let ledger = audit.join("adjudication.tsv");
    if ledger.is_symlink() || (ledger.exists() && !ledger.is_file()) {
        return server_error("ui: verdict: ledger not a regular file".into())
            .map(Outcome::Response);
    }
    let mut candidate = match candidate_file(&audit, bytes) {
        Ok(candidate) => candidate,
        Err(e) => return server_error(e).map(Outcome::Response),
    };
    if config.fault {
        candidate.remove = false;
        return Ok(Outcome::Crash);
    }
    // Under the lock only a writer that ignores it (an editor, a checkout) changes the file meanwhile.
    let current = if ledger.exists() {
        fs::read(&ledger).ok().map(|b| digest(&b))
    } else {
        Some(b"absent".to_vec())
    };
    if current.as_deref() != Some(expected) {
        // No form carries an empty digest: the kernel answers with its conflict page.
        if let Ok(models) = &mut state.models {
            for document in models.iter_mut().flat_map(|m| &mut m.documents) {
                document.decided = Vec::new();
            }
        }
        return kernel_response(req, state).map(Outcome::Response);
    }
    if fs::rename(&candidate.path, &ledger).is_err() {
        return server_error("ui: verdict: ledger write failed".into()).map(Outcome::Response);
    }
    candidate.remove = false;
    Ok(Outcome::Response(response.into()))
}

pub(super) fn decode_path(raw: &str) -> Vec<u8> {
    let bytes = raw.split('?').next().unwrap_or("").as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let value = char::from(bytes[i + 1])
                .to_digit(16)
                .zip(char::from(bytes[i + 2]).to_digit(16));
            if let Some((hi, lo)) = value {
                out.push((hi * 16 + lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    text(&out).into_bytes()
}
fn unhex(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut bytes = s.bytes().peekable();
    while let Some(c) = bytes.next() {
        // Python bytes.fromhex accepts VT; Rust's ASCII whitespace set excludes it.
        if c.is_ascii_whitespace() || c == b'\x0b' {
            continue;
        }
        let hi = char::from(c).to_digit(16)?;
        let lo = char::from(bytes.next()?).to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
    }
    Some(out)
}
fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 20 {
        return false;
    }
    for (i, c) in b.iter().enumerate() {
        let separator = match i {
            4 | 7 => Some(b'-'),
            10 => Some(b'T'),
            13 | 16 => Some(b':'),
            19 => Some(b'Z'),
            _ => None,
        };
        if separator.map_or(!c.is_ascii_digit(), |separator| *c != separator) {
            return false;
        }
    }
    let num = |a, z| s[a..z].parse::<u32>().unwrap_or(0);
    let (year, month, day, hour, minute, second) = (
        num(0, 4),
        num(5, 7),
        num(8, 10),
        num(11, 13),
        num(14, 16),
        num(17, 19),
    );
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    year > 0
        && (1..=12).contains(&month)
        && (1..=days).contains(&day)
        && hour < 24
        && minute < 60
        && second < 60
}
fn utc_now() -> Result<String> {
    let seconds = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_secs()).map_err(|_| "ui: clock out of range")?,
        Err(e) => {
            -i64::try_from(e.duration().as_secs()).map_err(|_| "ui: clock out of range")?
                - i64::from(e.duration().subsec_nanos() != 0)
        }
    };
    let day = seconds.div_euclid(86400);
    let tod = seconds.rem_euclid(86400);
    let z = day + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    if !(1..=9999).contains(&year) {
        return Err("ui: clock out of range".into());
    }
    Ok(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        tod / 3600,
        tod / 60 % 60,
        tod % 60
    ))
}
pub(super) fn parse(args: &[String]) -> Option<Arguments> {
    if args.len() < 2 {
        return None;
    }
    let mut root = None;
    let mut headers = BTreeMap::new();
    let mut config = Config::new(8377);
    let mut body = None;
    let mut seen = BTreeMap::new();
    let mut flags = false;
    let mut i = 2;
    while i < args.len() {
        let flag = args[i].as_str();
        if [
            "--header",
            "--body",
            "--body-hex",
            "--token",
            "--session",
            "--now",
            "--commit",
            "--fault",
        ]
        .contains(&flag)
        {
            flags = true;
            i += 1;
            let value = args.get(i)?;
            let key = if flag == "--body-hex" { "--body" } else { flag };
            if flag != "--header" && seen.insert(key, ()).is_some() {
                return None;
            }
            match flag {
                "--header" => {
                    let (name, value) = value.split_once(':')?;
                    if name.is_empty() {
                        return None;
                    }
                    headers.insert(name.to_lowercase(), value.to_owned());
                }
                "--body" => body = Some(value.as_bytes().to_vec()),
                "--body-hex" => body = Some(unhex(value)?),
                "--token" => config.token = value.as_bytes().to_vec(),
                "--session" => {
                    if !valid_hex(value, 64) {
                        return None;
                    }
                    config.session = value.as_bytes().to_vec();
                }
                "--now" => {
                    if !valid_date(value) {
                        return None;
                    }
                    config.now = value.as_bytes().to_vec();
                }
                "--commit" => {
                    if !valid_hex(value, 40) {
                        return None;
                    }
                    config.commit = Some(value.as_bytes().to_vec());
                }
                _ => {
                    if value != "after-tmp-write" {
                        return None;
                    }
                    config.fault = true;
                }
            }
        } else {
            if flag.starts_with("--") || flags || root.is_some() {
                return None;
            }
            root = Some(PathBuf::from(flag));
        }
        i += 1;
    }
    let host = headers
        .remove("host")
        .unwrap_or_else(|| "127.0.0.1:8377".into())
        .into_bytes();
    let origin = headers.remove("origin").map(String::into_bytes);
    let cookie = headers.remove("cookie").map(String::into_bytes);
    let content_type = headers
        .remove("content-type")
        .unwrap_or_else(|| {
            if body.is_some() {
                "application/x-www-form-urlencoded".into()
            } else {
                String::new()
            }
        })
        .into_bytes();
    let request = ERequest {
        method: args[0].as_bytes().to_vec(),
        path: decode_path(&args[1]),
        host,
        origin,
        content_type,
        cookie,
        body,
    };
    Some(Arguments {
        root: root.unwrap_or_else(|| PathBuf::from(".")),
        request,
        config,
    })
}
pub(super) fn execute(args: &Arguments) -> Result<u8> {
    match respond(&args.root, &args.request, &args.config)? {
        Outcome::Crash => Ok(3),
        Outcome::Response(response) => {
            let mut bytes = format!("HTTP {}\n", response.status).into_bytes();
            for (name, value) in response.headers()? {
                bytes.extend_from_slice(format!("{name}: {value}\n").as_bytes());
            }
            bytes.push(b'\n');
            bytes.extend_from_slice(&response.body);
            crate::say(&bytes);
            Ok(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The last step of a decision, against a writer that ignores the lock: its bytes stay.
    #[test]
    fn a_ledger_that_changed_since_the_snapshot_stays() {
        let seed = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ckc-fuzz/corpus/form/approve"
        );
        let (req, mut state) = super::super::fuzz::posted(&fs::read(seed).unwrap());
        let root = std::env::temp_dir().join(format!("ckc-install-{}", std::process::id()));
        let audit = root.join("guidelines/a/audit");
        let ledger = audit.join("adjudication.tsv");
        fs::create_dir_all(&audit).unwrap();
        let corpus = Corpus {
            root: root.clone(),
            commit: String::new(),
            ids: vec!["a".into()],
        };
        let mut post = || {
            let EPostOutcome::Prepared {
                candidate,
                expected_ledger,
                response,
            } = ckc_kernel::contract::ui_post_outcome(&req, &state)
            else {
                panic!("the seed is not prepared");
            };
            let config = Config::new(8765);
            let (bytes, expected) = (&candidate, &expected_ledger);
            let out = install(
                &corpus, &req, &config, &mut state, bytes, expected, response,
            );
            let Ok(Outcome::Response(response)) = out else {
                panic!("no answer");
            };
            let files = fs::read_dir(&audit).unwrap().count();
            (
                response.status,
                fs::read(&ledger).unwrap() == candidate,
                files,
            )
        };
        assert_eq!(post(), (303, true, 1));
        // The state still says that no ledger exists.
        fs::write(&ledger, "another writer").unwrap();
        assert_eq!(post(), (409, false, 1));
        assert_eq!(fs::read(&ledger).unwrap(), b"another writer");
        fs::remove_dir_all(root).unwrap();
    }
}

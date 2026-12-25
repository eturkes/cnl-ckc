// Toolchain + bump recipe checks (.agent/archive/contracts/n14.md): each case runs one justfile
// recipe through the real `just` inside a private fixture root, with the network and the toolchain
// mocked. A failed version probe must fail its recipe, `amend-manifest` must refuse a staged
// manifest edit, and `bump-tool` must leave the lock untouched on a bad digest. Each probe and
// guard case also runs a planted pre-fix form of its recipe, which must slip through, so every run
// shows the check able to fire. CKC_RECIPES_JUSTFILE replaces the repo justfile (red replay).
use sha2::Digest;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn justfile() -> String {
    let path = std::env::var_os("CKC_RECIPES_JUSTFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("justfile"));
    fs::read_to_string(path).unwrap()
}

// The test's own `just`; recipes see the fixture PATH alone.
fn just() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|dir| dir.join("just"))
        .find(|p| p.is_file())
        .expect("recipes: no `just` on PATH (run through `just test`)")
}

fn hex(bytes: &[u8]) -> String {
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | (u32::from(b) << (16 - 8 * i)));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                ALPHABET[((n >> (18 - 6 * i)) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

fn put(path: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn put_exec(path: &Path, script: &str) {
    put(path, script);
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

// A version probe prints `line`; a failing one then exits 23, so only its status tells.
fn probe(path: &Path, line: &str, fails: bool) {
    let exit = if fails { "exit 23\n" } else { "" };
    put_exec(
        path,
        &format!("#!/usr/bin/env bash\nprintf '%s\\n' '{line}'\n{exit}"),
    );
}

// Replaces the single occurrence of each anchor; any other count fails the plant.
fn plant(text: &str, edits: &[(&str, &str)]) -> String {
    let mut text = text.to_owned();
    for (old, new) in edits {
        assert_eq!(text.matches(old).count(), 1, "plant anchor {old:?}");
        text = text.replacen(old, new, 1);
    }
    text
}

fn show(out: &Output) -> String {
    format!(
        "rc {:?}\nstdout: {}\nstderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn tar(dir: &Path, members: &[&str]) -> Vec<u8> {
    let out = dir.join("archive.tar.gz");
    let status = Command::new("tar")
        .arg("-czf")
        .arg(&out)
        .arg("-C")
        .arg(dir)
        .args(members)
        .status()
        .unwrap();
    assert!(status.success(), "tar {members:?}");
    let bytes = fs::read(&out).unwrap();
    fs::remove_file(out).unwrap();
    bytes
}

// Mock curl: the last bare argument names the URL; routes.tsv maps it to a data file.
const CURL: &str = r#"#!/usr/bin/env bash
out= url=
while [ "$#" -gt 0 ]; do
    case "$1" in
        -o) out=$2; shift 2 ;;
        -A | -H | --retry | --max-time | --proto) shift 2 ;;
        -*) shift ;;
        *) url=$1; shift ;;
    esac
done
src=$(awk -F'\t' -v u="$url" '$1 == u {print $2; exit}' "$MOCK_DATA/routes.tsv")
[ -n "$src" ] || { echo "mock curl: no route for $url" >&2; exit 22; }
if [ -n "$out" ]; then cp "$MOCK_DATA/$src" "$out"; else cat "$MOCK_DATA/$src"; fi
"#;

// Mock nested `just`: logs its arguments; a recipe's own check of its products runs for real.
const JUST: &str = r#"#!/usr/bin/env bash
echo "$*" >> "$MOCK_DATA/just.log"
case "$1" in
    tools | _relock) exit 0 ;;
    _guidelines-unchanged) exec "$REAL_JUST" --justfile justfile "$@" ;;
    *) exit 96 ;;
esac
"#;

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scratch(name: &str) -> Scratch {
    // One flat entry per test: removing it leaves nothing behind under rust/target/recipes/.
    let dir = root().join(format!("rust/target/recipes/{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    Scratch(dir)
}

struct Fixture {
    root: PathBuf,
    toolchain: PathBuf,
    mock: PathBuf,
    data: PathBuf,
}

impl Fixture {
    fn new(scratch: &Scratch, case: &str, justfile: &str) -> Fixture {
        let root = scratch.0.join(case);
        let fx = Fixture {
            toolchain: root.join("toolchain"),
            mock: root.join("mock"),
            data: root.join("data"),
            root,
        };
        put(&fx.root.join("justfile"), justfile);
        put(&fx.data.join("routes.tsv"), "");
        fs::create_dir_all(fx.root.join("tmp")).unwrap();
        put_exec(&fx.mock.join("curl"), CURL);
        put_exec(&fx.mock.join("just"), JUST);
        fx
    }

    fn route(&self, url: &str, body: impl AsRef<[u8]>) {
        let table = self.data.join("routes.tsv");
        let mut routes = fs::read_to_string(&table).unwrap();
        let name = format!("r{}", routes.lines().count());
        put(&self.data.join(&name), body);
        routes.push_str(&format!("{url}\t{name}\n"));
        put(&table, routes);
    }

    fn command(&self, program: &Path) -> Command {
        let mut c = Command::new(program);
        c.current_dir(&self.root)
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin", self.mock.display()))
            .env("HOME", &self.root)
            .env("TMPDIR", self.root.join("tmp"))
            .env("CKC_TOOLCHAIN", &self.toolchain)
            .env("CKC_BIN", self.mock.join("ckc"))
            .env("MOCK_DATA", &self.data)
            .env("REAL_JUST", just())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            // A fixture root sits inside this repository's rust/target: git stops at the root, so
            // a recipe never reads or writes the repository's own index, objects or step ledger.
            .env("GIT_CEILING_DIRECTORIES", self.root.parent().unwrap())
            .env("GIT_AUTHOR_NAME", "fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@localhost")
            .env("GIT_COMMITTER_NAME", "fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@localhost");
        c
    }

    fn run(&self, recipe: &str, args: &[&str]) -> Output {
        self.command(&just())
            .arg("--justfile")
            .arg(self.root.join("justfile"))
            .arg("--working-directory")
            .arg(&self.root)
            .arg(recipe)
            .args(args)
            .output()
            .unwrap()
    }

    fn git(&self, args: &[&str]) -> String {
        let out = self.command(Path::new("git")).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", show(&out));
        String::from_utf8(out.stdout).unwrap()
    }

    fn calls(&self) -> String {
        fs::read_to_string(self.data.join("just.log")).unwrap_or_default()
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.root.join(rel)).unwrap()
    }
}

// The `<name>:` recipe of `text`: its header line through its last indented line.
fn recipe<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text
        .find(&format!("\n{name}:"))
        .unwrap_or_else(|| panic!("no {name} recipe"))
        + 1;
    let body = &text[start..];
    let end = body
        .match_indices('\n')
        .map(|(i, _)| i + 1)
        .find(|&i| !body[i..].starts_with(' '))
        .unwrap_or(body.len());
    &body[..end]
}

// A `key=value` word of the swipl recipe (`v=`, `sha=`).
fn swipl_field(text: &str, key: &str) -> String {
    recipe(text, "swipl")
        .split([' ', ';', '\n'])
        .find_map(|w| w.strip_prefix(key))
        .unwrap_or_else(|| panic!("swipl recipe holds no {key}"))
        .to_owned()
}

#[test]
fn swipl_version_probe_fails_the_recipe() {
    let s = scratch("swipl");
    let text = justfile();
    let (version, pin) = (swipl_field(&text, "v="), swipl_field(&text, "sha="));
    let line = format!("SWI-Prolog version {version} for x86_64-linux");
    // The cached-prefix path: the pin matches, so the recipe skips the build.
    let case = |name: &str, justfile: &str, fails: bool| {
        let fx = Fixture::new(&s, name, justfile);
        let prefix = fx.toolchain.join(format!("swipl-{version}"));
        put(&prefix.join(".pin"), format!("{pin}\n"));
        probe(&prefix.join("bin/swipl"), &line, fails);
        put_exec(
            &fx.mock.join("uv"),
            "#!/usr/bin/env bash\necho /usr/bin/true\n",
        );
        fx.run("swipl", &[])
    };
    let out = case("control", &text, false);
    assert_eq!(out.status.code(), Some(0), "control: {}", show(&out));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("swipl: ok {line}\n")
    );
    let out = case("probe-fails", &text, true);
    assert_ne!(
        out.status.code(),
        Some(0),
        "a failed swipl --version passed: {}",
        show(&out)
    );
    let planted = plant(
        &text,
        &[(
            "    ver=$(\"$T/bin/swipl\" --version)\n    echo \"swipl: ok $ver\"\n",
            "    echo \"swipl: ok $(\"$T/bin/swipl\" --version)\"\n",
        )],
    );
    let out = case("planted", &planted, true);
    assert_eq!(
        out.status.code(),
        Some(0),
        "the planted pre-fix swipl recipe no longer slips through: {}",
        show(&out)
    );
    // A uv that supplies no CPython 3.15 (the CI runner has no uv): swipl installs, python3 stays unlinked.
    let fx = Fixture::new(&s, "no-python", &text);
    let prefix = fx.toolchain.join(format!("swipl-{version}"));
    put(&prefix.join(".pin"), format!("{pin}\n"));
    probe(&prefix.join("bin/swipl"), &line, false);
    put_exec(&fx.mock.join("uv"), "#!/usr/bin/env bash\nexit 2\n");
    let out = fx.run("swipl", &[]);
    assert_eq!(out.status.code(), Some(0), "no-python: {}", show(&out));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("swipl: ok {line}\n")
    );
    assert!(
        fs::symlink_metadata(fx.toolchain.join("bin/python3")).is_err(),
        "a python3 shim without uv's CPython"
    );
}

// One bump-verus run against a fixture release: its asset digest, tag commit, the channel
// + vstd version the contents API answers, and the z3 + rustc probes.
fn verus_case(
    s: &Scratch,
    name: &str,
    justfile: &str,
    failing: &str,
    channel: &str,
    vstd: &str,
) -> (Output, Fixture) {
    let manifest = rust_manifest(&RUST_COMPONENTS.map(|(file, body)| (file, hex(body.as_bytes()))));
    let sha = hex(manifest.as_bytes());
    verus_case_with(s, name, justfile, failing, channel, vstd, (&manifest, &sha))
}

// The six components `just tools` installs: fixture file name + bytes.
const RUST_COMPONENTS: [(&str, &str); 6] = [
    ("rustc-1.96.0-x86_64-unknown-linux-gnu.tar.xz", "rustc\n"),
    (
        "rust-std-1.96.0-x86_64-unknown-linux-gnu.tar.xz",
        "rust-std gnu\n",
    ),
    (
        "rust-std-1.96.0-x86_64-unknown-linux-musl.tar.xz",
        "rust-std musl\n",
    ),
    ("cargo-1.96.0-x86_64-unknown-linux-gnu.tar.xz", "cargo\n"),
    ("clippy-1.96.0-x86_64-unknown-linux-gnu.tar.xz", "clippy\n"),
    (
        "rustfmt-1.96.0-x86_64-unknown-linux-gnu.tar.xz",
        "rustfmt\n",
    ),
];
const RUST_DIST: &str = "https://static.rust-lang.org/dist";

// A channel manifest naming each (file, xz_hash) under its package section, in RUST_COMPONENTS order,
// beside a package `just tools` never installs.
fn rust_manifest(components: &[(&str, String)]) -> String {
    let sections = [
        "rustc.target.x86_64-unknown-linux-gnu",
        "rust-std.target.x86_64-unknown-linux-gnu",
        "rust-std.target.x86_64-unknown-linux-musl",
        "cargo.target.x86_64-unknown-linux-gnu",
        "clippy-preview.target.x86_64-unknown-linux-gnu",
        "rustfmt-preview.target.x86_64-unknown-linux-gnu",
    ];
    let mut text = "manifest-version = \"2\"\ndate = \"2026-08-30\"\n\n[pkg.rust-docs.target.x86_64-unknown-linux-gnu]\navailable = true\nxz_url = \"https://static.rust-lang.org/dist/2026-08-30/rust-docs-1.96.0-x86_64-unknown-linux-gnu.tar.xz\"\nxz_hash = \"0000000000000000000000000000000000000000000000000000000000000000\"\n".to_owned();
    for (section, (file, hash)) in sections.iter().zip(components) {
        text.push_str(&format!(
            "\n[pkg.{section}]\navailable = true\nxz_url = \"{RUST_DIST}/2026-08-30/{file}\"\nxz_hash = \"{hash}\"\n"
        ));
    }
    text
}

// verus.lock's rows for RUST_COMPONENTS under a manifest with sha256 `manifest_sha`.
fn rust_rows(channel: &str, manifest_sha: &str) -> String {
    let mut rows = format!(
        "rust_manifest_url\t{RUST_DIST}/channel-rust-{channel}.toml\nrust_manifest_sha256\t{manifest_sha}\n"
    );
    for (file, body) in RUST_COMPONENTS {
        rows.push_str(&format!(
            "rust_component\t{RUST_DIST}/2026-08-30/{file}\t{}\n",
            hex(body.as_bytes())
        ));
    }
    rows
}

// `served` = the channel manifest bytes + the sha256 its published .sha256 names.
fn verus_case_with(
    s: &Scratch,
    name: &str,
    justfile: &str,
    failing: &str,
    channel: &str,
    vstd: &str,
    served: (&str, &str),
) -> (Output, Fixture) {
    let (manifest, manifest_sha) = served;
    let tag = "release/0.2026.08.30.b432e82";
    let api = "https://api.github.com/repos/verus-lang/verus";
    let commit = "b".repeat(40);
    let tc = format!("{channel}-x86_64-unknown-linux-gnu");
    let content = |text: String| format!(r#"{{"content": "{}"}}"#, base64(text.as_bytes()));
    let fx = Fixture::new(s, name, justfile);
    fx.route(
        &format!("{api}/releases/tags/release%2F0.2026.08.30.b432e82"),
        format!(
            r#"{{"prerelease": false, "assets": [{{"name": "verus-0.2026.08.30.b432e82-x86-linux.zip", "digest": "sha256:{}"}}]}}"#,
            "a".repeat(64)
        ),
    );
    fx.route(
        &format!("{api}/git/ref/tags/{tag}"),
        format!(r#"{{"object": {{"type": "commit", "sha": "{commit}"}}}}"#),
    );
    fx.route(
        &format!("{api}/contents/rust-toolchain.toml?ref={commit}"),
        content(format!("[toolchain]\nchannel = \"{channel}\"\n")),
    );
    fx.route(
        &format!("{api}/contents/source/vstd/Cargo.toml?ref={commit}"),
        content(format!(
            "[package]\nname = \"vstd\"\nversion = \"{vstd}\"\n"
        )),
    );
    fx.route(
        &format!("{RUST_DIST}/channel-rust-{channel}.toml.sha256"),
        format!("{manifest_sha}  channel-rust-{channel}.toml\n"),
    );
    fx.route(
        &format!("{RUST_DIST}/channel-rust-{channel}.toml"),
        manifest,
    );
    put(
        &fx.root.join("rust/verus.lock"),
        verus_case_seed("rust/verus.lock"),
    );
    put(
        &fx.root.join("rust/kani.lock"),
        "bootstrap_rustc_toolchain\told\nbootstrap_rustc_version\told\n",
    );
    put(
        &fx.root.join("rust/rust-toolchain.toml"),
        "channel = \"old\"\n",
    );
    put(&fx.root.join("rust/Cargo.toml"), "vstd = \"=old\"\n");
    probe(
        &fx.toolchain.join("verus-x86-linux/z3"),
        "Z3 version 4.15.2 - 64 bit",
        failing == "z3",
    );
    probe(
        &fx.toolchain
            .join(format!("rustup/toolchains/{tc}/bin/rustc")),
        "rustc 1.96.0 (fixture 2026-08-30)",
        failing == "rustc",
    );
    let out = fx.run("bump-verus", &[tag]);
    (out, fx)
}

#[test]
fn bump_verus_version_probes_fail_the_recipe() {
    let s = scratch("bump-verus");
    let text = justfile();
    let vstd = "0.0.0-2026-08-30-0058";
    let case = |name: &str, justfile: &str, failing: &str| {
        verus_case(&s, name, justfile, failing, "1.96.0", vstd)
    };
    let (out, fx) = case("control", &text, "");
    assert_eq!(out.status.code(), Some(0), "control: {}", show(&out));
    let manifest = rust_manifest(&RUST_COMPONENTS.map(|(file, body)| (file, hex(body.as_bytes()))));
    assert_eq!(
        fx.read("rust/verus.lock"),
        format!(
            "verus_release\trelease/0.2026.08.30.b432e82\nverus_asset\tverus-0.2026.08.30.b432e82-x86-linux.zip\nverus_asset_sha256\t{}\nverus_asset_url\thttps://github.com/verus-lang/verus/releases/download/release%2F0.2026.08.30.b432e82/verus-0.2026.08.30.b432e82-x86-linux.zip\nrustc_toolchain\t1.96.0-x86_64-unknown-linux-gnu\n{}z3_version\t4.15.2\n",
            "a".repeat(64),
            rust_rows("1.96.0", &hex(manifest.as_bytes()))
        )
    );
    assert!(
        fx.read("rust/kani.lock")
            .contains("bootstrap_rustc_version\trustc 1.96.0 (fixture 2026-08-30)\n")
    );
    assert_eq!(fx.calls(), format!("tools\n_relock vstd {vstd}\n"));
    let z3 = r#""{{ TOOLCHAIN }}/verus-x86-linux/z3" --version | awk '{print $3}'"#;
    let rustc = r#""$RUSTUP_HOME/toolchains/$tc/bin/rustc" --version"#;
    let plants = [
        (
            "z3",
            [
                (format!("    z3=$({z3})\n"), String::new()),
                (
                    "set_row rust/verus.lock z3_version \"$z3\"".to_owned(),
                    format!("set_row rust/verus.lock z3_version \"$({z3})\""),
                ),
            ],
        ),
        (
            "rustc",
            [
                (format!("    brv=$({rustc})\n"), String::new()),
                (
                    "set_row rust/kani.lock bootstrap_rustc_version \"$brv\"".to_owned(),
                    format!("set_row rust/kani.lock bootstrap_rustc_version \"$({rustc})\""),
                ),
            ],
        ),
    ];
    for (failing, edits) in &plants {
        let (out, fx) = case(&format!("{failing}-fails"), &text, failing);
        assert_ne!(
            out.status.code(),
            Some(0),
            "a failed {failing} --version passed: {}",
            show(&out)
        );
        assert!(!fx.calls().contains("_relock"), "{failing}: relocked");
        let edits: Vec<(&str, &str)> = edits
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let (out, fx) = case(
            &format!("{failing}-planted"),
            &plant(&text, &edits),
            failing,
        );
        assert_eq!(
            out.status.code(),
            Some(0),
            "the planted pre-fix {failing} probe no longer slips through: {}",
            show(&out)
        );
        assert!(fx.calls().contains("_relock"));
    }
}

// Upstream strings feed sed (`s/…/$channel/`: GNU sed's `e` flag runs a command) and the lock
// rows (security review SEC I2): each must match its shape before the recipe writes anything.
#[test]
fn bump_verus_refuses_upstream_strings_outside_their_shapes() {
    let s = scratch("bump-verus-strings");
    let text = justfile();
    // bump-verus' get() is the justfile's only `--max-time 60` bump client.
    assert!(
        text.contains(
            "    get() { curl -sSfL --retry 3 --max-time 60 --proto '=https' -A lock-bump"
        ),
        "bump-verus get() without --proto '=https'"
    );
    let files = [
        "rust/verus.lock",
        "rust/kani.lock",
        "rust/rust-toolchain.toml",
        "rust/Cargo.toml",
    ];
    let hostile = [
        ("channel", "1.0/e;s/x/y", "0.0.0-2026-08-30-0058"),
        ("vstd", "1.96.0", "0.0.0\"/e;s/x/y"),
    ];
    for (what, channel, vstd) in hostile {
        let (out, fx) = verus_case(&s, &format!("{what}-hostile"), &text, "", channel, vstd);
        assert_ne!(out.status.code(), Some(0), "{what}: {}", show(&out));
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("bump-verus: unexpected"),
            "{what}: {}",
            show(&out)
        );
        let before: Vec<String> = files
            .iter()
            .map(|f| verus_case_seed(f).to_owned())
            .collect();
        for (f, seed) in files.iter().zip(&before) {
            assert_eq!(&fx.read(f), seed, "{what}: {f} rewritten");
        }
        assert_eq!(fx.calls(), "", "{what}: nested just ran");
    }
    // A manifest entry outside its shape (a quote + sed command in a file name) or manifest bytes
    // off their published .sha256 stop the recipe before any write too.
    let good = RUST_COMPONENTS.map(|(file, body)| (file, hex(body.as_bytes())));
    let mut bad = good.clone();
    bad[3].0 = "cargo\"/e;s/x/y.tar.xz";
    let (hostile, honest) = (rust_manifest(&bad), rust_manifest(&good));
    let manifests = [
        (
            "manifest-entry",
            &hostile,
            hex(hostile.as_bytes()),
            "unexpected manifest entry for cargo",
        ),
        (
            "manifest-digest",
            &honest,
            "b".repeat(64),
            "manifest digest mismatch",
        ),
    ];
    for (what, manifest, sha, why) in manifests {
        let (out, fx) = verus_case_with(
            &s,
            what,
            &text,
            "",
            "1.96.0",
            "0.0.0-2026-08-30-0058",
            (manifest, &sha),
        );
        assert_ne!(out.status.code(), Some(0), "{what}: {}", show(&out));
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(&format!("bump-verus: {why}")),
            "{what}: {}",
            show(&out)
        );
        for f in files {
            assert_eq!(fx.read(f), verus_case_seed(f), "{what}: {f} rewritten");
        }
        assert_eq!(fx.calls(), "", "{what}: nested just ran");
    }
    // The pre-fix recipe (no shape checks) writes the lock rows before its sed runs.
    let checks = &text[text
        .find("    # Upstream strings reach sed + the lock rows")
        .unwrap()
        ..text
            .find("    tc=\"$channel-x86_64-unknown-linux-gnu\"")
            .unwrap()];
    let planted = plant(&text, &[(checks, "")]);
    let (_, fx) = verus_case(
        &s,
        "channel-planted",
        &planted,
        "",
        "1.0/e;s/x/y",
        "0.0.0-2026-08-30-0058",
    );
    assert_ne!(
        fx.read("rust/verus.lock"),
        verus_case_seed("rust/verus.lock"),
        "the planted pre-fix recipe no longer slips through"
    );
}

// The bytes verus_case seeds into each file it lets the recipe rewrite.
fn verus_case_seed(file: &str) -> &'static str {
    match file {
        "rust/verus.lock" => {
            "verus_release\told\nverus_asset\told\nverus_asset_sha256\told\nverus_asset_url\told\nrustc_toolchain\told\nrust_manifest_url\told\nrust_manifest_sha256\told\nrust_component\told\told\nrust_component\told\told\nz3_version\told\n"
        }
        "rust/kani.lock" => "bootstrap_rustc_toolchain\told\nbootstrap_rustc_version\told\n",
        "rust/rust-toolchain.toml" => "channel = \"old\"\n",
        "rust/Cargo.toml" => "vstd = \"=old\"\n",
        _ => unreachable!("{file}"),
    }
}

// Mock rustup: logs its arguments, then each file of the RUSTUP_DIST_SERVER mirror + its sha256,
// and lays down the toolchain's rustc.
const RUSTUP: &str = r#"#!/usr/bin/env bash
{
    echo "$*"
    if [ -n "${RUSTUP_DIST_SERVER:-}" ]; then
        (cd "${RUSTUP_DIST_SERVER#file://}" && find . \( -type f -o -type l \) | sort | while read -r f; do
            printf '%s %s\n' "$f" "$(sha256sum < "$f" | cut -d' ' -f1)"
        done)
    fi
} >> "$MOCK_DATA/rustup.log"
mkdir -p "$RUSTUP_HOME/toolchains/$4/bin"
printf '#!/bin/sh\n' > "$RUSTUP_HOME/toolchains/$4/bin/rustc"
chmod +x "$RUSTUP_HOME/toolchains/$4/bin/rustc"
"#;

// One `just tools` run whose only open install is the Rust toolchain: tools.lock holds no row,
// ESLint + Verus sit installed at their pins, and curl serves the manifest + components, each
// with one byte flipped where named.
fn tools_case(s: &Scratch, name: &str, justfile: &str, flipped: &str) -> Fixture {
    let fx = Fixture::new(s, name, justfile);
    let flip = |what: &str, bytes: &[u8]| {
        let mut bytes = bytes.to_vec();
        if what == flipped {
            bytes[0] ^= 1;
        }
        bytes
    };
    let manifest = rust_manifest(&RUST_COMPONENTS.map(|(file, body)| (file, hex(body.as_bytes()))));
    fx.route(
        &format!("{RUST_DIST}/channel-rust-1.96.0.toml"),
        flip("manifest", manifest.as_bytes()),
    );
    for (file, body) in RUST_COMPONENTS {
        fx.route(
            &format!("{RUST_DIST}/2026-08-30/{file}"),
            flip(file, body.as_bytes()),
        );
    }
    put(
        &fx.root.join("rust/verus.lock"),
        format!(
            "key\tvalue\nverus_release\trelease/0.2026.08.30.b432e82\nverus_asset_sha256\t{}\nrustc_toolchain\t1.96.0-x86_64-unknown-linux-gnu\n{}z3_version\t4.15.2\n",
            "a".repeat(64),
            rust_rows("1.96.0", &hex(manifest.as_bytes()))
        ),
    );
    put(
        &fx.root.join("rust/tools.lock"),
        "tool\tversion\tasset\tsha256\turl\n",
    );
    let lock = "{\"lockfileVersion\": 3}\n";
    put(&fx.root.join("tools/eslint/package.json"), "{}\n");
    put(&fx.root.join("tools/eslint/package-lock.json"), lock);
    put_exec(
        &fx.toolchain
            .join("eslint/node_modules/eslint/bin/eslint.js"),
        "#!/bin/sh\n",
    );
    put(
        &fx.toolchain.join("eslint/.pin"),
        format!("{}\n", hex(lock.as_bytes())),
    );
    put_exec(&fx.toolchain.join("verus-x86-linux/verus"), "#!/bin/sh\n");
    put(
        &fx.toolchain.join("verus-x86-linux/.pin"),
        format!("{}\n", "a".repeat(64)),
    );
    put_exec(&fx.toolchain.join("cargo/bin/rustup"), RUSTUP);
    fx
}

// `just tools` installs the Rust toolchain from a local mirror of digest-checked files (security
// review SEC P2): rustup sees the pinned manifest + components alone, and a manifest or component
// off its verus.lock row stops the recipe before rustup runs.
#[test]
fn tools_installs_rust_from_the_pinned_manifest_alone() {
    let s = scratch("tools");
    let text = justfile();
    let rustup_log = |fx: &Fixture| fs::read_to_string(fx.data.join("rustup.log")).ok();
    let manifest = rust_manifest(&RUST_COMPONENTS.map(|(file, body)| (file, hex(body.as_bytes()))));
    let man_sha = hex(manifest.as_bytes());
    let mut mirror = vec![
        format!("./dist/channel-rust-1.96.0.toml {man_sha}"),
        format!(
            "./dist/channel-rust-1.96.0.toml.sha256 {}",
            hex(format!("{man_sha}  channel-rust-1.96.0.toml\n").as_bytes())
        ),
    ];
    for (file, body) in RUST_COMPONENTS {
        mirror.push(format!("./dist/2026-08-30/{file} {}", hex(body.as_bytes())));
    }
    mirror.sort();
    let expected = format!(
        "-q toolchain install 1.96.0-x86_64-unknown-linux-gnu --profile minimal --component clippy --component rustfmt --target x86_64-unknown-linux-musl\n{}\n",
        mirror.join("\n")
    );
    let fx = tools_case(&s, "control", &text, "");
    let out = fx.run("tools", &[]);
    assert_eq!(out.status.code(), Some(0), "control: {}", show(&out));
    assert_eq!(
        rustup_log(&fx).as_deref(),
        Some(expected.as_str()),
        "control mirror"
    );
    assert!(
        fx.toolchain.join("rust-toolchain/.pin").is_file(),
        "control: no pin"
    );
    // Installed at its pin: the next run leaves rustup alone.
    let out = fx.run("tools", &[]);
    assert_eq!(out.status.code(), Some(0), "rerun: {}", show(&out));
    assert_eq!(
        rustup_log(&fx).as_deref(),
        Some(expected.as_str()),
        "rerun ran rustup"
    );
    let flips = ["manifest", RUST_COMPONENTS[0].0, RUST_COMPONENTS[5].0];
    for flipped in flips {
        let fx = tools_case(&s, &format!("flip-{flipped}"), &text, flipped);
        let out = fx.run("tools", &[]);
        assert_ne!(
            out.status.code(),
            Some(0),
            "{flipped} flipped: {}",
            show(&out)
        );
        assert_eq!(rustup_log(&fx), None, "{flipped} flipped: rustup ran");
        assert!(
            !fx.toolchain.join("rustup/toolchains").exists()
                && !fx.toolchain.join("rust-toolchain/.pin").exists(),
            "{flipped} flipped: toolchain touched"
        );
    }
    // The pre-fix recipe: rustup fetches the channel manifest itself, so a flipped one installs.
    let tools = recipe(&text, "tools");
    let start = tools
        .find("    # rustup installs from a local mirror")
        .expect("tools: no mirror block");
    let end = tools
        .find("    if [ ! -x \"$T/verus-x86-linux/verus\" ]")
        .expect("tools: no verus block");
    let planted = plant(
        &text,
        &[(
            &tools[start..end],
            "    \"$T/cargo/bin/rustup\" -q toolchain install \"$tc\" --profile minimal --component clippy --component rustfmt \\\n        --target x86_64-unknown-linux-musl\n",
        )],
    );
    let fx = tools_case(&s, "planted", &planted, "manifest");
    let out = fx.run("tools", &[]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "the planted pre-fix tools recipe no longer slips through: {}",
        show(&out)
    );
    assert!(rustup_log(&fx).is_some(), "planted: rustup never ran");
}

const KANI_LOCK: &str = "# fixture\nkani_version\told\n";

// One bump-kani run against a fixture release: its installer crate, bundle (CBMC + Kissat
// probes), the manifest of its channel (`train`-<date>) and rustc.
fn kani_case(
    s: &Scratch,
    name: &str,
    justfile: &str,
    failing: &str,
    bad_digest: bool,
    train: &str,
) -> (Output, Fixture) {
    let fx = Fixture::new(s, name, justfile);
    let (v, host, tc) = (
        "0.68.0",
        "x86_64-unknown-linux-gnu",
        "1.96.0-x86_64-unknown-linux-gnu",
    );
    let src = fx.root.join("src");
    put(
        &src.join(format!("kani-verifier-{v}/rust-toolchain.toml")),
        format!("[toolchain]\nchannel = \"{train}-2026-08-25\"\n"),
    );
    put(
        &src.join(format!("kani-verifier-{v}/Cargo.lock")),
        format!(
            "version = 4\n\n[[package]]\nname = \"fixture-dep\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{}\"\n",
            "c".repeat(64)
        ),
    );
    let installer = tar(&src, &[&format!("kani-verifier-{v}")]);
    probe(
        &src.join(format!("kani-{v}/bin/cbmc")),
        "6.11.0 (fixture)",
        failing == "cbmc",
    );
    probe(
        &src.join(format!("kani-{v}/bin/kissat")),
        "4.0.3",
        failing == "kissat",
    );
    let bundle = tar(
        &src,
        &[
            &format!("kani-{v}/bin/cbmc"),
            &format!("kani-{v}/bin/kissat"),
        ],
    );
    let mut manifest = format!("[pkg.rustc]\nversion = \"1.96.0-{train} (fixture 2026-08-25)\"\n");
    for c in ["rustc", "rust-std", "cargo"] {
        manifest.push_str(&format!(
            "\n[pkg.{c}.target.{host}]\nxz_url = \"https://static.rust-lang.org/dist/2026-08-25/{c}-{train}-{host}.tar.xz\"\nxz_hash = \"{}\"\n",
            "d".repeat(64)
        ));
    }
    let api = "https://api.github.com/repos/model-checking/kani";
    let bundle_name = format!("kani-{v}-{host}.tar.gz");
    let bundle_url =
        format!("https://github.com/model-checking/kani/releases/download/kani-{v}/{bundle_name}");
    let manifest_name = format!("channel-rust-{train}.toml");
    let manifest_url = &format!("https://static.rust-lang.org/dist/2026-08-25/{manifest_name}");
    let checksum = if bad_digest {
        "0".repeat(64)
    } else {
        hex(&installer)
    };
    fx.route(
        &format!("{api}/git/ref/tags/kani-{v}"),
        format!(
            r#"{{"object": {{"type": "commit", "sha": "{}"}}}}"#,
            "e".repeat(40)
        ),
    );
    fx.route(
        &format!("{api}/releases/tags/kani-{v}"),
        format!(
            r#"{{"assets": [{{"name": "{bundle_name}", "browser_download_url": "{bundle_url}", "digest": "sha256:{}"}}]}}"#,
            hex(&bundle)
        ),
    );
    fx.route(
        &format!("https://crates.io/api/v1/crates/kani-verifier/{v}"),
        format!(r#"{{"version": {{"checksum": "{checksum}"}}}}"#),
    );
    fx.route(
        &format!("https://static.crates.io/crates/kani-verifier/kani-verifier-{v}.crate"),
        &installer,
    );
    fx.route(
        &format!("{manifest_url}.sha256"),
        format!("{}  {manifest_name}\n", hex(manifest.as_bytes())),
    );
    fx.route(manifest_url, &manifest);
    fx.route(&bundle_url, &bundle);
    put(
        &fx.root.join("rust/verus.lock"),
        format!("rustc_toolchain\t{tc}\n"),
    );
    put(&fx.root.join("rust/kani.lock"), KANI_LOCK);
    probe(
        &fx.toolchain
            .join(format!("rustup/toolchains/{tc}/bin/rustc")),
        "rustc 1.96.0 (fixture 2026-08-25)",
        failing == "rustc",
    );
    let out = fx.run("bump-kani", &[v]);
    (out, fx)
}

#[test]
fn bump_kani_version_probes_fail_the_recipe() {
    let s = scratch("bump-kani");
    let text = justfile();
    let host = "x86_64-unknown-linux-gnu";
    for (name, train) in [("control", "nightly"), ("beta", "beta")] {
        let (out, fx) = kani_case(&s, name, &text, "", false, train);
        assert_eq!(out.status.code(), Some(0), "{name}: {}", show(&out));
        let lock = fx.read("rust/kani.lock");
        for row in [
            format!("rust_channel\t{train}-2026-08-25\n"),
            format!("rust_manifest_asset\tchannel-rust-{train}.toml\n"),
            format!("rustc_component_asset\trustc-{train}-{host}.tar.xz\n"),
        ] {
            assert!(lock.contains(&row), "{name} lock lacks {row:?}:\n{lock}");
        }
    }
    for train in ["stable", "nightly-2026-08-25/x"] {
        let (out, fx) = kani_case(&s, "channel-shape", &text, "", false, train);
        assert_ne!(
            out.status.code(),
            Some(0),
            "channel {train}: {}",
            show(&out)
        );
        assert_eq!(fx.read("rust/kani.lock"), KANI_LOCK);
    }
    let (out, fx) = kani_case(&s, "rows", &text, "", false, "nightly");
    assert_eq!(out.status.code(), Some(0), "rows: {}", show(&out));
    let lock = fx.read("rust/kani.lock");
    for row in [
        "# fixture\n".to_owned(),
        format!("kani_commit\t{}\n", "e".repeat(40)),
        "bootstrap_rustc_version\trustc 1.96.0 (fixture 2026-08-25)\n".to_owned(),
        "cbmc_version\t6.11.0\n".to_owned(),
        "kissat_version\t4.0.3\n".to_owned(),
        format!("vendor_crate\tfixture-dep\t1.0.0\t{}\n", "c".repeat(64)),
    ] {
        assert!(lock.contains(&row), "control lock lacks {row:?}:\n{lock}");
    }
    let (out, fx) = kani_case(&s, "bad-digest", &text, "", true, "nightly");
    assert_ne!(out.status.code(), Some(0), "bad digest: {}", show(&out));
    assert_eq!(fx.read("rust/kani.lock"), KANI_LOCK);
    let cbmc = r#""$w/kani-$v/bin/cbmc" --version | awk '{print $1}'"#;
    let kissat = r#""$w/kani-$v/bin/kissat" --version"#;
    let rustc = r#""$RUSTUP_HOME/toolchains/$tc/bin/rustc" --version"#;
    let plants = [
        (
            "cbmc",
            vec![
                (format!("    cbmc=$({cbmc})\n"), String::new()),
                (
                    "for x in cbmc kissat rustc_v tc; do".to_owned(),
                    "for x in kissat rustc_v tc; do".to_owned(),
                ),
                (
                    "cbmc_version \"$cbmc\"".to_owned(),
                    format!("cbmc_version \"$({cbmc})\""),
                ),
            ],
        ),
        (
            "kissat",
            vec![
                (format!("    kissat=$({kissat})\n"), String::new()),
                (
                    "for x in cbmc kissat rustc_v tc; do".to_owned(),
                    "for x in cbmc rustc_v tc; do".to_owned(),
                ),
                (
                    "kissat_version \"$kissat\"".to_owned(),
                    format!("kissat_version \"$({kissat})\""),
                ),
            ],
        ),
        (
            "rustc",
            vec![
                (
                    format!("    brv=$({rustc}) || fail \"rustc $tc missing: run just tools\"\n"),
                    String::new(),
                ),
                (
                    "bootstrap_rustc_version \"$brv\" \\".to_owned(),
                    format!("bootstrap_rustc_version \"$({rustc})\" \\"),
                ),
            ],
        ),
    ];
    for (failing, edits) in &plants {
        let (out, fx) = kani_case(
            &s,
            &format!("{failing}-fails"),
            &text,
            failing,
            false,
            "nightly",
        );
        assert_ne!(
            out.status.code(),
            Some(0),
            "a failed {failing} --version passed: {}",
            show(&out)
        );
        assert_eq!(
            fx.read("rust/kani.lock"),
            KANI_LOCK,
            "{failing}: lock replaced"
        );
        let edits: Vec<(&str, &str)> = edits
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let (out, fx) = kani_case(
            &s,
            &format!("{failing}-planted"),
            &plant(&text, &edits),
            failing,
            false,
            "nightly",
        );
        assert_eq!(
            out.status.code(),
            Some(0),
            "the planted pre-fix {failing} probe no longer slips through: {}",
            show(&out)
        );
        assert_ne!(fx.read("rust/kani.lock"), KANI_LOCK);
    }
}

// A git fixture repo whose `ckc release-manifest` (CKC_BIN) writes one part a file of `guidelines/` + the
// digest of NOTICE.
const SHARED: &str = "release-manifest/shared.tsv";
fn manifest_repo(s: &Scratch, name: &str, justfile: &str) -> Fixture {
    let fx = Fixture::new(s, name, justfile);
    put(&fx.root.join("NOTICE"), "notice\n");
    put(&fx.root.join("README.md"), "readme\n");
    put(&fx.root.join("guidelines/a"), "a\n");
    put(
        &fx.root.join(SHARED),
        format!("{}  NOTICE\n", hex(b"notice\n")),
    );
    put(&fx.root.join("release-manifest/guidelines/a.tsv"), "a\n");
    put(
        &fx.root.join(".gitignore"),
        "/toolchain/\n/mock/\n/data/\n/tmp/\n",
    );
    put_exec(
        &fx.mock.join("ckc"),
        "#!/usr/bin/env bash
[ \"$1\" = release-manifest ] || exit 64
rm -f release-manifest/guidelines/*
for g in guidelines/*; do cp \"$g\" \"release-manifest/$g.tsv\"; done
sha256sum NOTICE > release-manifest/shared.tsv
",
    );
    fx.git(&["init", "-q"]);
    fx.git(&["add", "-A"]);
    fx.git(&["commit", "-q", "-m", "base"]);
    fx
}

// A staged manifest edit whose working file equals HEAD → (staged blob, HEAD).
fn stage_manifest_edit(fx: &Fixture) -> (String, String) {
    let path = fx.root.join(SHARED);
    let pristine = fs::read(&path).unwrap();
    put(&path, [pristine.as_slice(), b"staged edit\n"].concat());
    fx.git(&["add", "--", SHARED]);
    put(&path, &pristine);
    staged_manifest(fx)
}
fn staged_manifest(fx: &Fixture) -> (String, String) {
    (
        fx.git(&["rev-parse", &format!(":{SHARED}")]),
        fx.git(&["rev-parse", "HEAD"]),
    )
}

#[test]
fn amend_manifest_carries_every_part_and_nothing_else() {
    let s = scratch("amend-manifest");
    let text = justfile();

    let fx = manifest_repo(&s, "current", &text);
    let head = fx.git(&["rev-parse", "HEAD"]);
    let out = fx.run("amend-manifest", &[]);
    assert_eq!(out.status.code(), Some(0), "current: {}", show(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("amend-manifest: current"));
    assert_eq!(fx.git(&["rev-parse", "HEAD"]), head);

    // A changed shared file, a new guideline's part, the part of one that left.
    let fx = manifest_repo(&s, "stale", &text);
    let parent = fx.git(&["rev-parse", "HEAD"]);
    put(&fx.root.join("NOTICE"), "notice\nedited\n");
    put(&fx.root.join("guidelines/b"), "b\n");
    fs::remove_file(fx.root.join("guidelines/a")).unwrap();
    fx.git(&["add", "-A"]);
    fx.git(&["commit", "-q", "-m", "stale"]);
    let stale = fx.git(&["rev-parse", "HEAD"]);
    put(&fx.root.join("README.md"), "readme\nstaged\n");
    fx.git(&["add", "--", "README.md"]);
    let readme = fx.git(&["rev-parse", ":README.md"]);
    let out = fx.run("amend-manifest", &[]);
    assert_eq!(out.status.code(), Some(0), "stale: {}", show(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("amend-manifest: amended"));
    assert_eq!(fx.git(&["rev-parse", "HEAD^"]), parent);
    assert_eq!(
        fx.git(&[
            "diff",
            "--no-renames",
            "--name-status",
            stale.trim(),
            "HEAD"
        ]),
        "D\trelease-manifest/guidelines/a.tsv\nA\trelease-manifest/guidelines/b.tsv\nM\trelease-manifest/shared.tsv\n"
    );
    assert_eq!(fx.git(&["rev-parse", ":README.md"]), readme);
    let out = fx.run("amend-manifest", &[]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("amend-manifest: current"));

    for (name, path) in [
        ("dirty", SHARED),
        ("untracked", "release-manifest/guidelines/mine.tsv"),
    ] {
        let fx = manifest_repo(&s, name, &text);
        let head = fx.git(&["rev-parse", "HEAD"]);
        let path = fx.root.join(path);
        put(
            &path,
            [fs::read(&path).unwrap_or_default(), b"dirty\n".to_vec()].concat(),
        );
        let dirty = fs::read(&path).unwrap();
        let out = fx.run("amend-manifest", &[]);
        assert_eq!(out.status.code(), Some(2), "{name}: {}", show(&out));
        assert_eq!(fs::read(&path).unwrap(), dirty, "{name}");
        assert_eq!(fx.git(&["rev-parse", "HEAD"]), head, "{name}");
    }

    let fx = manifest_repo(&s, "staged-only", &text);
    let before = stage_manifest_edit(&fx);
    let out = fx.run("amend-manifest", &[]);
    assert_eq!(out.status.code(), Some(2), "staged-only: {}", show(&out));
    assert_eq!(
        staged_manifest(&fx),
        before,
        "staged-only: index or HEAD moved"
    );

    let planted = plant(
        &text,
        &[(
            "before=$(changes)",
            "before=$(git diff HEAD -- release-manifest)",
        )],
    );
    let fx = manifest_repo(&s, "staged-only-planted", &planted);
    let before = stage_manifest_edit(&fx);
    let out = fx.run("amend-manifest", &[]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "the planted working-file guard no longer slips through: {}",
        show(&out)
    );
    assert_ne!(
        staged_manifest(&fx),
        before,
        "planted guard: nothing replaced"
    );
}

const TOOLS_LOCK: &str = "tool\tversion\tasset\tsha256\turl
rustup-init\t1.29.1\trustup-init\t1111111111111111111111111111111111111111111111111111111111111111\thttps://static.rust-lang.org/rustup/archive/1.29.1/x86_64-unknown-linux-gnu/rustup-init
just\t1.58.0\tjust-1.58.0-x86_64-unknown-linux-musl.tar.gz\t3333333333333333333333333333333333333333333333333333333333333333\thttps://github.com/casey/just/releases/download/1.58.0/just-1.58.0-x86_64-unknown-linux-musl.tar.gz
zizmor\t1.30.1\tzizmor-x86_64-unknown-linux-gnu.tar.gz\t2222222222222222222222222222222222222222222222222222222222222222\thttps://github.com/zizmorcore/zizmor/releases/download/v1.30.1/zizmor-x86_64-unknown-linux-gnu.tar.gz
node\t24.22.0\tnode-v24.22.0-linux-x64.tar.xz\t4444444444444444444444444444444444444444444444444444444444444444\thttps://nodejs.org/dist/v24.22.0/node-v24.22.0-linux-x64.tar.xz
chrome-headless-shell\t155.0.8059.84\tchrome-headless-shell-linux64.zip\t5555555555555555555555555555555555555555555555555555555555555555\thttps://storage.googleapis.com/chrome-for-testing-public/155.0.8059.84/linux64/chrome-headless-shell-linux64.zip
";

// Where a bump control's digest comes from: the GitHub release API, rustup's `.sha256`,
// nodejs.org's SHASUMS256.txt, or the GCS object metadata of a Chrome for Testing asset (an md5
// that checks the download; the row pins the download's sha256).
enum Source {
    GitHub(&'static str),
    Rustup,
    Node,
    Gcs(&'static str),
}

// md5 of `chrome-headless-shell 156.0.7000.1 fixture asset\n`, base64 as GCS serves it.
const CFT_MD5: &str = "lwEUb9P188C1E6v8PPfR0g==";
const CFT_META: &str = "https://storage.googleapis.com/storage/v1/b/chrome-for-testing-public/o/156.0.7000.1%2Flinux64%2Fchrome-headless-shell-linux64.zip";

#[test]
fn bump_tool_writes_rows_from_release_data_and_refuses_bad_digests() {
    let s = scratch("bump-tool");
    let text = justfile();
    let fixture = |name: &str| {
        let fx = Fixture::new(&s, name, &text);
        put(&fx.root.join("rust/tools.lock"), TOOLS_LOCK);
        fx
    };
    // GitHub release JSON for one asset; `digest` = None drops the field.
    let release = |asset: &str, url: &str, digest: Option<&str>| {
        let digest = digest.map_or(String::new(), |d| format!(r#", "digest": "sha256:{d}""#));
        format!(r#"{{"assets": [{{"name": "{asset}", "browser_download_url": "{url}"{digest}}}]}}"#)
    };
    // Each control rewrites its row alone and installs through `just tools`.
    let controls = [
        (
            "zizmor",
            "1.31.0",
            Source::GitHub("https://api.github.com/repos/zizmorcore/zizmor/releases/tags/v1.31.0"),
            "zizmor-x86_64-unknown-linux-gnu.tar.gz",
            "https://github.com/zizmorcore/zizmor/releases/download/v1.31.0/zizmor-x86_64-unknown-linux-gnu.tar.gz",
        ),
        (
            "just",
            "1.59.0",
            Source::GitHub("https://api.github.com/repos/casey/just/releases/tags/1.59.0"),
            "just-1.59.0-x86_64-unknown-linux-musl.tar.gz",
            "https://github.com/casey/just/releases/download/1.59.0/just-1.59.0-x86_64-unknown-linux-musl.tar.gz",
        ),
        (
            "rustup-init",
            "1.29.2",
            Source::Rustup,
            "rustup-init",
            "https://static.rust-lang.org/rustup/archive/1.29.2/x86_64-unknown-linux-gnu/rustup-init",
        ),
        (
            "node",
            "24.23.0",
            Source::Node,
            "node-v24.23.0-linux-x64.tar.xz",
            "https://nodejs.org/dist/v24.23.0/node-v24.23.0-linux-x64.tar.xz",
        ),
        (
            "chrome-headless-shell",
            "156.0.7000.1",
            Source::Gcs(CFT_MD5),
            "chrome-headless-shell-linux64.zip",
            "https://storage.googleapis.com/chrome-for-testing-public/156.0.7000.1/linux64/chrome-headless-shell-linux64.zip",
        ),
    ];
    for (tool, version, source, asset, url) in controls {
        let fx = fixture(tool);
        let bytes = format!("{tool} {version} fixture asset\n");
        let digest = hex(bytes.as_bytes());
        match source {
            Source::GitHub(api) => fx.route(api, release(asset, url, Some(&digest))),
            Source::Rustup => fx.route(&format!("{url}.sha256"), format!("{digest} *./{asset}\n")),
            Source::Node => fx.route(
                "https://nodejs.org/dist/v24.23.0/SHASUMS256.txt",
                format!("{}  {asset}.sig\n{digest}  {asset}\n", "6".repeat(64)),
            ),
            Source::Gcs(md5) => fx.route(CFT_META, format!(r#"{{"md5Hash": "{md5}"}}"#)),
        }
        fx.route(url, &bytes);
        let out = fx.run("bump-tool", &[tool, version]);
        assert_eq!(out.status.code(), Some(0), "{tool}: {}", show(&out));
        let expected: String = TOOLS_LOCK
            .lines()
            .map(|row| {
                if row.split('\t').next() == Some(tool) {
                    format!("{tool}\t{version}\t{asset}\t{digest}\t{url}\n")
                } else {
                    format!("{row}\n")
                }
            })
            .collect();
        assert_eq!(fx.read("rust/tools.lock"), expected, "{tool} row");
        assert_eq!(fx.calls(), "tools\n", "{tool}: install");
        assert_eq!(
            fs::read(fx.toolchain.join("dl").join(asset)).unwrap(),
            bytes.as_bytes()
        );
    }
    // Digests that disagree with the download (GitHub, then GCS md5) and sources without one
    // (a GitHub release, a SHASUMS256.txt missing the asset): refused, untouched.
    let cft = "https://storage.googleapis.com/chrome-for-testing-public/156.0.7000.1/linux64/chrome-headless-shell-linux64.zip";
    for (name, md5) in [
        ("md5-mismatch", "euS8epvTd5yXpe+ELbSYlg=="),
        ("md5-missing", ""),
    ] {
        let fx = fixture(name);
        fx.route(CFT_META, format!(r#"{{"md5Hash": "{md5}"}}"#));
        fx.route(cft, "chrome-headless-shell 156.0.7000.1 fixture asset\n");
        let out = fx.run("bump-tool", &["chrome-headless-shell", "156.0.7000.1"]);
        assert_ne!(out.status.code(), Some(0), "{name}: {}", show(&out));
        assert_eq!(
            fx.read("rust/tools.lock"),
            TOOLS_LOCK,
            "{name}: lock changed"
        );
        assert_eq!(fx.calls(), "", "{name}: installed");
    }
    let fx = fixture("shasums-missing");
    let node = "https://nodejs.org/dist/v24.23.0/node-v24.23.0-linux-x64.tar.xz";
    fx.route(
        "https://nodejs.org/dist/v24.23.0/SHASUMS256.txt",
        format!("{}  node-v24.23.0-darwin-arm64.tar.gz\n", "6".repeat(64)),
    );
    fx.route(node, "node 24.23.0 fixture asset\n");
    let out = fx.run("bump-tool", &["node", "24.23.0"]);
    assert_ne!(
        out.status.code(),
        Some(0),
        "shasums-missing: {}",
        show(&out)
    );
    assert_eq!(
        fx.read("rust/tools.lock"),
        TOOLS_LOCK,
        "shasums-missing: lock changed"
    );
    assert_eq!(fx.calls(), "", "shasums-missing: installed");
    let api = "https://api.github.com/repos/zizmorcore/zizmor/releases/tags/v1.31.0";
    let asset = "zizmor-x86_64-unknown-linux-gnu.tar.gz";
    let url = "https://github.com/zizmorcore/zizmor/releases/download/v1.31.0/zizmor-x86_64-unknown-linux-gnu.tar.gz";
    let wrong = hex(b"another asset\n");
    for (name, digest) in [
        ("digest-mismatch", Some(wrong.as_str())),
        ("digest-missing", None),
    ] {
        let fx = fixture(name);
        fx.route(api, release(asset, url, digest));
        fx.route(url, "zizmor 1.31.0 fixture asset\n");
        let out = fx.run("bump-tool", &["zizmor", "1.31.0"]);
        assert_ne!(out.status.code(), Some(0), "{name}: {}", show(&out));
        assert_eq!(
            fx.read("rust/tools.lock"),
            TOOLS_LOCK,
            "{name}: lock changed"
        );
        assert_eq!(fx.calls(), "", "{name}: installed");
    }
}

// Mock cargo: logs its arguments; `metadata` + `update --dry-run` answer from fixture files per
// workspace (main | harness | fuzz), `metadata-fails` makes metadata exit 101.
const CARGO: &str = r#"#!/usr/bin/env bash
echo "$*" >> "$MOCK_DATA/cargo.log"
ws=main
case "$*" in *ckc-kani-harness/Cargo.toml*) ws=harness ;; *ckc-fuzz/Cargo.toml*) ws=fuzz ;; esac
case "$*" in
    *metadata*) [ ! -e "$MOCK_DATA/metadata-fails" ] || exit 101; cat "$MOCK_DATA/metadata-$ws.json" ;;
    *"update --dry-run"*"/free/"*) # the copy without the members' own pins
        [ "$ws" != main ] || ! grep -rq '"=' "$(dirname "${*: -1}")" || { echo "a pin is left" >&2; exit 1; }
        cat "$MOCK_DATA/update-free-$ws.txt" >&2 2> /dev/null || cat "$MOCK_DATA/update-$ws.txt" >&2 ;;
    *"update --dry-run"*) cat "$MOCK_DATA/update-$ws.txt" >&2 ;;
esac
"#;

const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

// The CI container digest of every `outdated` fixture.
const IMAGE: &str = "6666666666666666666666666666666666666666666666666666666666666666";

// Upstream SWI-Prolog for one `outdated` run: swi-prolog.org's latest stable + Docker Hub's
// digest of that version's tag (None = no such tag).
struct Swipl<'a> {
    latest: &'a str,
    digest: Option<&'a str>,
}

// One `outdated` fixture tree: member ckc pins sha2 `=0.11.0` (held by ckc alone), requires
// zlib-x `^1.0` (a newer major exists), and reaches syn through ext-macro; both CI container
// jobs pin the swipl recipe's version at IMAGE; node pins the Current line's 26.1.0.
fn outdated_fixture(
    s: &Scratch,
    name: &str,
    justfile: &str,
    metadata_fails: bool,
    swipl: Swipl,
) -> Fixture {
    let fx = Fixture::new(s, name, justfile);
    let image = format!(
        "      image: docker.io/library/swipl:{}@sha256:{IMAGE}\n",
        swipl_field(justfile, "v=")
    );
    put(&fx.root.join(".github/workflows/ci.yml"), image.repeat(2));
    fx.route(
        "https://www.swi-prolog.org/download/stable/src/swipl-latest.tar.gz",
        format!(
            "HTTP/2 303 \r\nlocation: /download/stable/src/swipl-{}.tar.gz\r\n\r\nHTTP/2 200 \r\n\r\n",
            swipl.latest
        ),
    );
    if let Some(digest) = swipl.digest {
        fx.route(
            &format!(
                "https://hub.docker.com/v2/repositories/library/swipl/tags/{}",
                swipl.latest
            ),
            format!(
                r#"{{"name": "{}", "digest": "sha256:{digest}"}}"#,
                swipl.latest
            ),
        );
    }
    put_exec(&fx.mock.join("cargo"), CARGO);
    put_exec(&fx.mock.join("sleep"), "#!/usr/bin/env bash\nexit 0\n");
    let rust = fx.root.join("rust");
    put(
        &rust.join("Cargo.toml"),
        "[workspace]\nmembers = [\"ckc\"]\n",
    );
    put(
        &rust.join("ckc-kani-harness/Cargo.toml"),
        "[package]\nname = \"ckc-kani-harness\"\n",
    );
    let package = |name: &str, version: &str, source: bool, deps: &[&str]| {
        let mut p = format!("\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n");
        if source {
            p.push_str(&format!("source = \"{REGISTRY}\"\n"));
        }
        if !deps.is_empty() {
            p.push_str("dependencies = [\n");
            for d in deps {
                p.push_str(&format!(" \"{d}\",\n"));
            }
            p.push_str("]\n");
        }
        p
    };
    put(
        &rust.join("Cargo.lock"),
        [
            "version = 4\n".to_owned(),
            package("ckc", "0.1.0", false, &["ext-macro", "sha2", "zlib-x"]),
            package("ext-macro", "1.0.0", true, &["syn"]),
            package("sha2", "0.11.0", true, &[]),
            package("syn", "2.0.1", true, &[]),
            package("zlib-x", "1.0.0", true, &[]),
        ]
        .concat(),
    );
    put(
        &rust.join("ckc-kani-harness/Cargo.lock"),
        [
            "version = 4\n".to_owned(),
            package("ckc-kani-harness", "0.0.0", false, &[]),
        ]
        .concat(),
    );
    put(
        &rust.join("ckc-fuzz/Cargo.toml"),
        "[package]\nname = \"ckc-fuzz\"\n",
    );
    put(
        &rust.join("ckc-fuzz/Cargo.lock"),
        [
            "version = 4\n".to_owned(),
            package("ckc-fuzz", "0.0.0", false, &["sha2"]),
            package("sha2", "0.11.0", true, &[]),
        ]
        .concat(),
    );
    put(
        &rust.join("tools.lock"),
        format!(
            "tool\tversion\tasset\tsha256\turl\njust\t1.58.0\tjust.tar.gz\t{}\thttps://github.com/casey/just/releases/download/1.58.0/just.tar.gz
node\t26.1.0\tnode.tar.xz\t{}\thttps://nodejs.org/dist/v26.1.0/node-v26.1.0-linux-x64.tar.xz
chrome-headless-shell\t155.0.8059.84\tchs.zip\t{}\thttps://storage.googleapis.com/chrome-for-testing-public/155.0.8059.84/linux64/chrome-headless-shell-linux64.zip\n",
            "3".repeat(64),
            "4".repeat(64),
            "5".repeat(64)
        ),
    );
    put(
        &rust.join("verus.lock"),
        "verus_release\trelease/0.2026.10.04.426d8b0\nrustc_toolchain\t1.97.1-x86_64-unknown-linux-gnu\nz3_version\t4.16.0\n",
    );
    put(&rust.join("kani.lock"), "kani_version\t0.68.0\n");
    put(
        &fx.data.join("metadata-main.json"),
        r#"{"packages": [{"name": "ckc", "version": "0.1.0", "dependencies": [
            {"name": "ext-macro", "req": "^1.0"}, {"name": "sha2", "req": "=0.11.0"}, {"name": "zlib-x", "req": "^1.0"}]}]}"#,
    );
    put(
        &fx.data.join("metadata-harness.json"),
        r#"{"packages": [{"name": "ckc-kani-harness", "version": "0.0.0", "dependencies": []}]}"#,
    );
    put(
        &fx.data.join("metadata-fuzz.json"),
        r#"{"packages": [{"name": "ckc-fuzz", "version": "0.0.0", "dependencies": [{"name": "sha2", "req": "=0.11.0"}]}]}"#,
    );
    let dry_run = "     Locking 0 packages to latest compatible versions\nwarning: aborting update due to dry run\n";
    put(&fx.data.join("update-main.txt"), dry_run);
    put(&fx.data.join("update-harness.txt"), dry_run);
    put(&fx.data.join("update-fuzz.txt"), dry_run);
    if metadata_fails {
        put(&fx.data.join("metadata-fails"), "");
    }
    let api = "https://api.github.com/repos";
    fx.route(
        &format!("{api}/verus-lang/verus/releases/latest"),
        r#"{"tag_name": "release/0.2026.10.04.426d8b0"}"#,
    );
    fx.route(
        &format!("{api}/model-checking/kani/releases/latest"),
        r#"{"tag_name": "kani-0.68.0"}"#,
    );
    fx.route(
        &format!("{api}/casey/just/releases/latest"),
        r#"{"tag_name": "1.58.0"}"#,
    );
    // Latest node = the highest released version, the Current line included (user ruling),
    // wherever index.json lists it; a prerelease (v27.0.0-alpha.0.0.0) is no release.
    fx.route(
        "https://nodejs.org/dist/index.json",
        r#"[{"version": "v27.0.0-alpha.0.0.0", "lts": false}, {"version": "v24.22.0", "lts": "Krypton"}, {"version": "v26.1.0", "lts": false}, {"version": "v24.21.0", "lts": "Krypton"}]"#,
    );
    fx.route(
        "https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions.json",
        r#"{"channels": {"Stable": {"version": "155.0.8059.84"}, "Beta": {"version": "156.0.8100.2"}}}"#,
    );
    for (name, latest) in [
        ("ext-macro", "1.0.0"),
        ("sha2", "0.11.1"),
        ("syn", "3.0.0"),
        ("zlib-x", "2.0.0"),
    ] {
        fx.route(
            &format!("https://crates.io/api/v1/crates/{name}"),
            format!(r#"{{"crate": {{"max_stable_version": "{latest}"}}}}"#),
        );
    }
    fx
}

fn outdated_case(
    s: &Scratch,
    name: &str,
    justfile: &str,
    metadata_fails: bool,
    swipl: Swipl,
) -> Output {
    outdated_fixture(s, name, justfile, metadata_fails, swipl).run("outdated", &[])
}

#[test]
fn outdated_reports_a_crate_only_own_pins_hold_as_drift() {
    let s = scratch("outdated");
    let text = justfile();
    let v = swipl_field(&text, "v=");
    let current = || Swipl {
        latest: &v,
        digest: Some(IMAGE),
    };
    let head = format!(
        "verus\trelease/0.2026.10.04.426d8b0\trelease/0.2026.10.04.426d8b0\tok
rustc_toolchain\t1.97.1-x86_64-unknown-linux-gnu\t-\tfollows verus
z3_version\t4.16.0\t-\tfollows verus
kani\t0.68.0\t0.68.0\tok
swipl\t{v}\t{v}\tok
swipl-image\t{v}@sha256:{IMAGE}\t{v}@sha256:{IMAGE}\tok
tool:just\t1.58.0\t1.58.0\tok
tool:node\t26.1.0\t26.1.0\tok
tool:chrome-headless-shell\t155.0.8059.84\t155.0.8059.84\tok
crate:ext-macro\t1.0.0\t1.0.0\tok
"
    );
    let tail = "crate:syn\t2.0.1\t3.0.0\theld\tby ext-macro 1.0.0
crate:zlib-x\t1.0.0\t2.0.0\theld\tby ckc 0.1.0
";
    let out = outdated_case(&s, "own-pin", &text, false, current());
    assert_eq!(out.status.code(), Some(1), "own pin: {}", show(&out));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!(
            "{head}crate:sha2\t0.11.0\t0.11.1\tdrift\tpinned by ckc 0.1.0 (=0.11.0), ckc-fuzz 0.0.0 (=0.11.0)\n{tail}outdated: 11 pins, 1 drift, 2 held, 0 errors\n"
        )
    );
    // A pin beside another requirement: held as long as that one holds the crate too, drift once an
    // unpinned run would move it.
    let shared = |name: &str, moves: bool| {
        let fx = outdated_fixture(&s, name, &text, false, current());
        put(
            &fx.data.join("metadata-fuzz.json"),
            r#"{"packages": [{"name": "ckc-fuzz", "version": "0.0.0", "dependencies": [{"name": "sha2", "req": "^0.11"}]}]}"#,
        );
        if moves {
            put(
                &fx.data.join("update-free-main.txt"),
                "    Updating sha2 v0.11.0 -> v0.11.1\n",
            );
        }
        let out = fx.run("outdated", &[]);
        let row = String::from_utf8_lossy(&out.stdout).into_owned();
        let row = row.lines().find(|l| l.starts_with("crate:sha2\t"));
        (out.status.code(), row.unwrap_or_default().to_owned())
    };
    let row = |status: &str| format!("crate:sha2\t0.11.0\t0.11.1\t{status}");
    let held = row("held\tby ckc 0.1.0, ckc-fuzz 0.0.0");
    assert_eq!(shared("shared-held", false), (Some(0), held));
    let drift = row("drift\tpinned by ckc 0.1.0 (=0.11.0)");
    assert_eq!(shared("shared-pin", true), (Some(1), drift));
    // The last row of the tool lock counts without its line end.
    let fx = outdated_fixture(&s, "no-line-end", &text, false, current());
    let lock = fx.root.join("rust/tools.lock");
    let rows = fs::read_to_string(&lock).unwrap();
    put(&lock, rows.trim_end());
    assert_eq!(
        String::from_utf8_lossy(&fx.run("outdated", &[]).stdout),
        String::from_utf8_lossy(&out.stdout)
    );
    // An unreadable member requirement set is an error, never a silent `held`.
    let out = outdated_case(&s, "metadata-fails", &text, true, current());
    assert_eq!(out.status.code(), Some(2), "metadata fails: {}", show(&out));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("cargo-metadata:Cargo.toml\t-\t?\terror\n"),
        "metadata fails: {}",
        show(&out)
    );
    // The pre-rule recipe reports the own pin as held: rc 0, nothing for the weekly job.
    let planted = plant(
        &text,
        &[(
            "        elif [ -n \"$pin\" ]; then report \"crate:$name\" \"$version\" \"$latest\" drift \"pinned by $pin\"\n",
            "",
        )],
    );
    let out = outdated_case(&s, "own-pin-planted", &planted, false, current());
    assert_eq!(
        out.status.code(),
        Some(0),
        "the planted pre-rule recipe no longer slips through: {}",
        show(&out)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("crate:sha2\t0.11.0\t0.11.1\theld\tby ckc 0.1.0, ckc-fuzz 0.0.0\n")
    );
}

// SWI-Prolog drift (user ruling): the swipl recipe's version vs swi-prolog.org's latest stable,
// the CI container's version@digest vs Docker Hub's digest of that version's tag. The fixture's
// sha2 own pin always drifts, so the summary line carries the SWI share of the counts.
#[test]
fn outdated_reports_swipl_source_and_image_drift() {
    let s = scratch("outdated-swipl");
    let text = justfile();
    let v = swipl_field(&text, "v=");
    let newer = "99.0.1";
    let other = "7".repeat(64);
    let lines = |out: &Output| -> Vec<String> {
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| l.starts_with("swipl") || l.starts_with("outdated:"))
            .map(str::to_owned)
            .collect()
    };
    let out = outdated_case(
        &s,
        "newer",
        &text,
        false,
        Swipl {
            latest: newer,
            digest: Some(&other),
        },
    );
    assert_eq!(out.status.code(), Some(1), "newer: {}", show(&out));
    assert_eq!(
        lines(&out),
        [
            format!("swipl\t{v}\t{newer}\tdrift"),
            format!("swipl-image\t{v}@sha256:{IMAGE}\t{newer}@sha256:{other}\tdrift"),
            "outdated: 11 pins, 3 drift, 2 held, 0 errors".to_owned(),
        ]
    );
    // Docker Hub rebuilt the pinned version's tag: the image alone drifts.
    let out = outdated_case(
        &s,
        "rebuilt",
        &text,
        false,
        Swipl {
            latest: &v,
            digest: Some(&other),
        },
    );
    assert_eq!(
        lines(&out),
        [
            format!("swipl\t{v}\t{v}\tok"),
            format!("swipl-image\t{v}@sha256:{IMAGE}\t{v}@sha256:{other}\tdrift"),
            "outdated: 11 pins, 2 drift, 2 held, 0 errors".to_owned(),
        ]
    );
    // No Docker Hub tag for the latest release: an error, never ok.
    let out = outdated_case(
        &s,
        "no-tag",
        &text,
        false,
        Swipl {
            latest: newer,
            digest: None,
        },
    );
    assert_eq!(out.status.code(), Some(2), "no tag: {}", show(&out));
    assert_eq!(
        lines(&out),
        [
            format!("swipl\t{v}\t{newer}\tdrift"),
            format!("swipl-image\t{v}@sha256:{IMAGE}\t?\terror"),
            "outdated: 11 pins, 2 drift, 2 held, 1 errors".to_owned(),
        ]
    );
    // The pre-rule recipe reports no SWI row: a newer release passes unseen.
    let planted = plant(
        &text,
        &[
            ("    report swipl \"${sv:-?}\" \"${sv:+$sl}\"\n", ""),
            (
                "    report swipl-image \"${img:-?}\" \"${hub:+$sl@$hub}\"\n",
                "",
            ),
        ],
    );
    let out = outdated_case(
        &s,
        "planted",
        &planted,
        false,
        Swipl {
            latest: newer,
            digest: Some(&other),
        },
    );
    assert_eq!(
        lines(&out),
        ["outdated: 9 pins, 1 drift, 2 held, 0 errors"],
        "the planted pre-rule recipe no longer slips through: {}",
        show(&out)
    );
}

// Latest node = the highest released version, the Current line included (user ruling): a pin on
// the LTS line drifts once a newer Current release exists.
#[test]
fn outdated_reads_nodes_highest_release() {
    let s = scratch("outdated-node");
    let text = justfile();
    let v = swipl_field(&text, "v=");
    let node = |name: &str, justfile: &str| {
        let fx = outdated_fixture(
            &s,
            name,
            justfile,
            false,
            Swipl {
                latest: &v,
                digest: Some(IMAGE),
            },
        );
        let lock = fx.root.join("rust/tools.lock");
        put(
            &lock,
            fs::read_to_string(&lock)
                .unwrap()
                .replace("26.1.0", "24.22.0"),
        );
        let out = fx.run("outdated", &[]);
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find(|l| l.starts_with("tool:node\t"))
            .unwrap_or_else(|| panic!("{name}: no node row: {}", show(&out)))
            .to_owned()
    };
    assert_eq!(node("lts-pin", &text), "tool:node\t24.22.0\t26.1.0\tdrift");
    let filter = r#"jq -r '[.[].version | select(test("^v[0-9]+\\.[0-9]+\\.[0-9]+$")) | ltrimstr("v") | split(".") | map(tonumber)] | max | select(. != null) | map(tostring) | join(".")')"#;
    // The pre-fix recipe parses every dotted part as a number: the prerelease reds the row
    // (weekly `updates` run 41478585911).
    let unfiltered = plant(
        &text,
        &[(
            filter,
            r#"jq -r '[.[].version | ltrimstr("v") | split(".") | map(tonumber)] | max | select(. != null) | map(tostring) | join(".")')"#,
        )],
    );
    assert_eq!(
        node("prerelease-planted", &unfiltered),
        "tool:node\t24.22.0\t?\terror",
        "the planted unfiltered recipe no longer reds on a prerelease"
    );
    // The pre-rule recipe reads the newest LTS line: the newer Current release passes unseen.
    let planted = plant(
        &text,
        &[(
            filter,
            r#"jq -r '[.[] | select(.lts != false)][0].version // empty' | sed 's/^v//')"#,
        )],
    );
    assert_eq!(
        node("lts-pin-planted", &planted),
        "tool:node\t24.22.0\t24.22.0\tok",
        "the planted pre-rule recipe no longer slips through"
    );
}

#[test]
fn bump_crate_moves_a_members_own_pin() {
    let s = scratch("bump-crate");
    let text = justfile();
    let ckc_toml = "[dependencies]\nflate2 = { version = \"=1.1.10\", default-features = false }\nsha2 = { version = \"=0.11.0\", default-features = false }\nsha2-extra = \"=0.11.0\"\n";
    let harness_toml = "[dependencies]\nsha2 = \"0.11\"\n";
    let workspace_toml = "[workspace]\nmembers = [\"ckc\"]\n\n[workspace.dependencies]\nvstd = \"=0.0.0-2026-08-30-0159\"\n";
    let case = |name: &str, justfile: &str| {
        let fx = Fixture::new(&s, name, justfile);
        put_exec(&fx.mock.join("cargo"), CARGO);
        put_exec(
            &fx.mock.join("ckc"),
            "#!/usr/bin/env bash\n[ \"$1 $2 $3\" = \"trust-audit --write rust\" ] || exit 64\n",
        );
        let rust = fx.root.join("rust");
        put(&rust.join("Cargo.toml"), workspace_toml);
        put(&rust.join("ckc/Cargo.toml"), ckc_toml);
        put(&rust.join("ckc-kani-harness/Cargo.toml"), harness_toml);
        put(
            &rust.join("Cargo.lock"),
            format!(
                "version = 4\n\n[[package]]\nname = \"sha2\"\nversion = \"0.11.0\"\nsource = \"{REGISTRY}\"\n"
            ),
        );
        put(&rust.join("ckc-kani-harness/Cargo.lock"), "version = 4\n");
        put(
            &rust.join("ckc-fuzz/Cargo.lock"),
            "version = 4\n\n[[package]]\nname = \"sha2\"\nversion = \"0.11.0\"\n",
        );
        put(
            &rust.join("verus.lock"),
            "rustc_toolchain\t1.97.1-x86_64-unknown-linux-gnu\n",
        );
        put(
            &rust.join("trust/escape-allowlist.tsv"),
            "path\ttoken\tcount\tline\n",
        );
        let out = fx.run("bump-crate", &["sha2", "0.11.1"]);
        (out, fx)
    };
    let (out, fx) = case("own-pin", &text);
    assert_eq!(out.status.code(), Some(0), "bump-crate: {}", show(&out));
    assert_eq!(
        fx.read("rust/ckc/Cargo.toml"),
        ckc_toml.replace(
            "sha2 = { version = \"=0.11.0\"",
            "sha2 = { version = \"=0.11.1\""
        )
    );
    assert_eq!(fx.read("rust/Cargo.toml"), workspace_toml);
    assert_eq!(fx.read("rust/ckc-kani-harness/Cargo.toml"), harness_toml);
    let rust = fx.root.join("rust");
    let r = rust.display();
    assert_eq!(
        fs::read_to_string(fx.data.join("cargo.log")).unwrap(),
        format!(
            "update -q --manifest-path {r}/Cargo.toml -p sha2 --precise 0.11.1\nupdate -q --manifest-path {r}/ckc-fuzz/Cargo.toml -p sha2 --precise 0.11.1\nvendor -q --locked --manifest-path {r}/Cargo.toml --sync {r}/ckc-kani-harness/Cargo.toml {r}/vendor\n"
        )
    );
    // The pre-rule recipe leaves the pin, so cargo's --precise relock fails on a real tree.
    let planted = plant(
        &text,
        &[(
            "        sed -i -E 's/^({{ crate }} = (\\{ *version = )?\")=[^\"]*\"/\\1={{ version }}\"/' \"$toml\"\n",
            "",
        )],
    );
    let (out, fx) = case("own-pin-planted", &planted);
    assert_eq!(out.status.code(), Some(0), "planted: {}", show(&out));
    assert_eq!(
        fx.read("rust/ckc/Cargo.toml"),
        ckc_toml,
        "the planted pre-rule recipe no longer slips through"
    );
}

// Mock cargo for `test`: a run whose second binary dies by a signal, as cargo reports it: no
// panic, no `test result` line, the cause only in cargo's own error lines; exits 101.
const CARGO_TEST: &str = r#"#!/usr/bin/env bash
cat <<'LOG'
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.40s
     Running unittests src/lib.rs (target/debug/deps/ckc-0123456789abcdef)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests/aaa_abort.rs (target/debug/deps/aaa_abort-33c9abcd291590e3)
error: test failed, to rerun pass `-p ckc --test aaa_abort`

Caused by:
  process didn't exit successfully: `/x/rust/target/debug/deps/aaa_abort-33c9abcd291590e3 --quiet` (signal: 6, SIGABRT: process abort signal)
LOG
exit 101
"#;

#[test]
fn test_recipe_names_a_binary_that_dies_without_a_result() {
    let s = scratch("test-recipe");
    let text = justfile();
    let case = |name: &str, justfile: &str| {
        let fx = Fixture::new(&s, name, justfile);
        put_exec(&fx.mock.join("cargo"), CARGO_TEST);
        fs::create_dir_all(fx.root.join("rust")).unwrap();
        let out = fx.run("test", &[]);
        (out, fx)
    };
    let (out, fx) = case("signal", &text);
    assert_eq!(out.status.code(), Some(101), "signal: {}", show(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in [
        "test: 1 binaries, 7 passed, 0 failed, 0 ignored\n",
        "test: no result line: aaa_abort\n",
        "error: test failed, to rerun pass `-p ckc --test aaa_abort`\n",
        "(signal: 6, SIGABRT: process abort signal)\n",
        "test: rc 101, log kept at rust/target/test.log\n",
    ] {
        assert!(stdout.contains(line), "missing {line:?}: {}", show(&out));
    }
    assert!(
        fx.read("rust/target/test.log").contains("SIGABRT"),
        "log kept"
    );
    // The pre-fix recipe (temp log deleted, panics + failure lists alone) prints no cause.
    let planted = plant(
        &text,
        &[
            ("        [ -z \"$lost\" ] || printf '%s\\n' \"$lost\"\n", ""),
            (
                "        grep -E \"^error|process didn't exit successfully\" \"$log\" | head -40\n",
                "",
            ),
            (
                "        echo \"test: rc $rc, log kept at rust/$log\"\n",
                "        rm -f \"$log\"\n",
            ),
        ],
    );
    let (out, fx) = case("signal-planted", &planted);
    assert_eq!(out.status.code(), Some(101), "planted: {}", show(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stdout.contains("SIGABRT") && !stdout.contains("aaa_abort"),
        "the planted pre-fix recipe no longer slips through: {}",
        show(&out)
    );
    assert!(!fx.root.join("rust/target/test.log").exists());
}

// A binary that ends well without its result line: no test of it counts.
#[test]
fn test_recipe_fails_on_a_binary_without_a_result_whatever_cargo_says() {
    let s = scratch("test-silent");
    let text = justfile();
    let silent = CARGO_TEST
        .split_once("error: test failed")
        .unwrap()
        .0
        .to_owned()
        + "LOG\nexit 0\n";
    let case = |name: &str, justfile: &str| {
        let fx = Fixture::new(&s, name, justfile);
        put_exec(&fx.mock.join("cargo"), &silent);
        fs::create_dir_all(fx.root.join("rust")).unwrap();
        fx.run("test", &[])
    };
    let out = case("control", &text);
    assert_eq!(out.status.code(), Some(1), "{}", show(&out));
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains("test: no result line: aaa_abort\n"), "{said}");
    let planted = plant(
        &text,
        &[(
            "    if [ \"$rc\" -eq 0 ] && [ -n \"$lost\" ]; then rc=1; fi\n",
            "",
        )],
    );
    let out = case("planted", &planted);
    assert_eq!(out.status.code(), Some(0), "{}", show(&out));
}

// Mock cargo with two failing binaries, honoring `--no-fail-fast` as cargo does: without it,
// the run stops after the first failing binary.
const CARGO_TWO_FAILURES: &str = r#"#!/usr/bin/env bash
nff=0
for a in "$@"; do [ "$a" = --no-fail-fast ] && nff=1; done
cat <<'LOG'
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.40s
     Running tests/aaa_fail.rs (target/debug/deps/aaa_fail-33c9abcd291590e3)
a1 --- FAILED
failures:
    a1

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

error: test failed, to rerun pass `-p ckc --test aaa_fail`
LOG
[ "$nff" = 1 ] || exit 101
cat <<'LOG'
     Running tests/bbb_fail.rs (target/debug/deps/bbb_fail-56fa083047ca9c05)
b1 --- FAILED
failures:
    b1

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

error: test failed, to rerun pass `-p ckc --test bbb_fail`
     Running tests/ccc_ok.rs (target/debug/deps/ccc_ok-00112867f077590f)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

error: 2 targets failed:
    `-p ckc --test aaa_fail`
    `-p ckc --test bbb_fail`
LOG
exit 101
"#;

#[test]
fn test_recipe_reports_every_failing_binary() {
    let s = scratch("test-every-binary");
    let text = justfile();
    let case = |name: &str, justfile: &str| {
        let fx = Fixture::new(&s, name, justfile);
        put_exec(&fx.mock.join("cargo"), CARGO_TWO_FAILURES);
        fs::create_dir_all(fx.root.join("rust")).unwrap();
        fx.run("test", &[])
    };
    let out = case("two-failures", &text);
    assert_eq!(out.status.code(), Some(101), "two failures: {}", show(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in [
        "test: 3 binaries, 4 passed, 3 failed, 0 ignored\n",
        "test: failed: aaa_fail (1 failed)\n",
        "test: failed: bbb_fail (2 failed)\n",
        "error: test failed, to rerun pass `-p ckc --test bbb_fail`\n",
    ] {
        assert!(stdout.contains(line), "missing {line:?}: {}", show(&out));
    }
    // The fail-fast recipe stops at the first failing binary: the second one goes unreported.
    let planted = plant(
        &text,
        &[(
            "--offline --no-fail-fast -- --quiet",
            "--offline -- --quiet",
        )],
    );
    let out = case("two-failures-planted", &planted);
    assert_eq!(out.status.code(), Some(101), "planted: {}", show(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("test: failed: aaa_fail (1 failed)\n") && !stdout.contains("bbb_fail"),
        "the planted fail-fast recipe no longer hides the second failure: {}",
        show(&out)
    );
}

// build-static inspects the static binary: a failed readelf, a grep that cannot read
// the binary, or dynamic markers ahead of a long readelf listing (an early `grep -q`
// exit = SIGPIPE under pipefail) must each fail the recipe, never print its green line.
#[test]
fn build_static_inspection_failures_fail_the_recipe() {
    let s = scratch("build-static");
    let text = justfile();
    let case = |name: &str, justfile: &str, readelf: &str, grep_fails: bool| {
        let fx = Fixture::new(&s, name, justfile);
        put_exec(&fx.mock.join("cargo"), "#!/usr/bin/env bash\nexit 0\n");
        put_exec(
            &fx.mock.join("rustc"),
            "#!/usr/bin/env bash\necho /fixture/sysroot\n",
        );
        put(
            &fx.root
                .join("rust/target/x86_64-unknown-linux-musl/release/ckc"),
            "fixture binary\n",
        );
        put_exec(&fx.mock.join("readelf"), readelf);
        if grep_fails {
            put_exec(
                &fx.mock.join("grep"),
                "#!/usr/bin/env bash\n[ \"$1\" != -qF ] || exit 2\nexec /usr/bin/grep \"$@\"\n",
            );
        }
        fx.run("build-static", &[])
    };
    let quiet = "#!/usr/bin/env bash\necho 'ELF Header:'\n";
    let fails = "#!/usr/bin/env bash\nexit 23\n";
    let long = "#!/usr/bin/env bash\ncase \"$1\" in -lW) echo '  INTERP' ;; -dW) echo ' (NEEDED)' ;; esac\nfor ((i = 0; i < 20000; i++)); do echo 'ELF filler line'; done\n";
    let green = |out: &Output| {
        out.status.code() == Some(0) && out.stdout.ends_with(b"gate: build-static ok\n")
    };
    let out = case("control", &text, quiet, false);
    assert!(green(&out), "control: {}", show(&out));
    for (name, readelf, grep_fails) in [
        ("readelf-fails", fails, false),
        ("grep-fails", quiet, true),
        ("dynamic-long", long, false),
    ] {
        let out = case(name, &text, readelf, grep_fails);
        assert!(
            out.status.code() != Some(0) && !out.stdout.ends_with(b"gate: build-static ok\n"),
            "{name} passed: {}",
            show(&out)
        );
    }
    let planted = plant(
        &text,
        &[(
            "    prog=$(readelf -lW \"$bin\"); dyn=$(readelf -dW \"$bin\")\n    if grep -q INTERP <<< \"$prog\" || grep -q NEEDED <<< \"$dyn\"; then\n",
            "    if readelf -lW \"$bin\" | grep -q INTERP || readelf -dW \"$bin\" | grep -q NEEDED; then\n",
        )],
    );
    let out = case("planted", &planted, fails, false);
    assert!(
        green(&out),
        "the planted pre-fix build-static no longer slips through: {}",
        show(&out)
    );
}

// `release-kb` publishes the archive `ckc dist build` writes, under the name its tag identifier
// gives, + its sidecar `<file>.sha256` = the `<sha256>  <file>` line it prints (never ckc's
// bag-named sidecar, which the mock fills with other bytes); an identifier outside
// `kb-YYYY-MM-DD[.<n>][-rc.<n>]`, a file that HEAD does not hold (an uncommitted review ledger) or
// a build that writes other than one archive leaves no destination. Each guard is planted away: a
// malformed identifier then names a published file, an uncommitted ledger is left out unseen.
#[test]
fn release_kb_publishes_the_archive_under_its_identifier() {
    let s = scratch("release-kb");
    let text = justfile();
    let bag = b"fixture bag bytes\n";
    let ledger = "guidelines/fx/audit/adjudication.tsv";
    let case = |name: &str, justfile: &str, archives: usize, args: &[&str]| {
        let fx = Fixture::new(&s, name, justfile);
        let mut ckc = String::from("#!/usr/bin/env bash\n[ \"$1 $2\" = 'dist build' ] || exit 9\n");
        for k in 0..archives {
            ckc.push_str(&format!(
                "printf 'fixture bag bytes\\n' > \"$3/cnl-ckc-kb-g{k:012}.tar.gz\"\necho sidecar > \"$3/cnl-ckc-kb-g{k:012}.tar.gz.sha256\"\n"
            ));
        }
        put_exec(&fx.mock.join("ckc"), &format!("{ckc}echo 'dist: ok'\n"));
        // just keeps the running script under TMPDIR = the fixture's tmp/
        put(&fx.root.join(".gitignore"), "/tmp/\n");
        fx.git(&["init", "-q"]);
        fx.git(&["add", "-A"]);
        fx.git(&["commit", "-qm", "fixture"]);
        if name.starts_with("uncommitted") {
            put(&fx.root.join(ledger), "row\n");
        }
        let out = fx.run("release-kb", args);
        (fx, out)
    };
    let listing = |dir: &Path| -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    for (name, args, dest, file) in [
        (
            "control",
            &["kb-2026-10-29-rc.1"][..],
            "dist",
            "cnl-ckc-kb-only-2026-10-29-rc.1.tar.gz",
        ),
        (
            "second-line",
            &["kb-2026-10-29.2", "out"][..],
            "out",
            "cnl-ckc-kb-only-2026-10-29.2.tar.gz",
        ),
    ] {
        let (fx, out) = case(name, &text, 1, args);
        assert_eq!(out.status.code(), Some(0), "{name}: {}", show(&out));
        let sidecar = format!("{file}.sha256");
        assert_eq!(
            listing(&fx.root.join(dest)),
            [file, sidecar.as_str()],
            "{name}: published files"
        );
        assert_eq!(
            fs::read(fx.root.join(dest).join(file)).unwrap(),
            bag,
            "{name}: bytes"
        );
        let line = format!("{}  {file}\n", hex(bag));
        assert_eq!(
            fs::read_to_string(fx.root.join(dest).join(&sidecar)).unwrap(),
            line,
            "{name}: sidecar"
        );
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            line,
            "{name}: checksum line"
        );
    }
    for (name, id, archives) in [
        ("no-rc-dot", "kb-2026-10-29-rc1", 1),
        ("no-prefix", "2026-10-29", 1),
        ("short-year", "kb-26-10-29", 1),
        ("path", "kb-2026-10-29-rc.1/x", 1),
        ("uncommitted", "kb-2026-10-29-rc.1", 1),
        ("no-archive", "kb-2026-10-29-rc.1", 0),
        ("two-archives", "kb-2026-10-29-rc.1", 2),
    ] {
        let (fx, out) = case(name, &text, archives, &[id]);
        assert_eq!(out.status.code(), Some(2), "{name}: {}", show(&out));
        assert!(!fx.root.join("dist").exists(), "{name}: wrote dist/");
    }
    let planted = plant(
        &text,
        &[(
            "    [[ \"$id\" =~ ^kb-",
            "    [[ \"$id\" =~ ^ ]] || [[ \"$id\" =~ ^kb-",
        )],
    );
    let unchecked = plant(
        &text,
        &[(
            "    [ -z \"$status\" ] || { echo \"release-kb:",
            "    true || { echo \"release-kb:",
        )],
    );
    for (name, justfile, id) in [
        ("planted", &planted, "kb-2026-10-29-rc1"),
        ("uncommitted-planted", &unchecked, "kb-2026-10-29-rc.1"),
    ] {
        let (fx, out) = case(name, justfile, 1, &[id]);
        let file = format!("dist/cnl-ckc-kb-only-{}.tar.gz", &id[3..]);
        assert!(
            out.status.code() == Some(0) && fx.root.join(file).is_file(),
            "{name}: the planted guard-free release-kb no longer slips through: {}",
            show(&out)
        );
    }
}

// rust/kani/bootstrap.sh over a cached install: a version probe that prints the pinned
// version and then exits 23 must fail the script, never stamp `kani: <v> ok`.
#[test]
fn kani_bootstrap_version_probes_fail_the_script() {
    let s = scratch("kani-bootstrap");
    let script = fs::read_to_string(root().join("rust/kani/bootstrap.sh")).unwrap();
    let base_lock = fs::read_to_string(root().join("rust/kani.lock")).unwrap();
    let data = b"fixture pinned bytes\n";
    let digest = hex(data);
    let lock: String = base_lock
        .lines()
        .map(|l| {
            let mut f: Vec<String> = l.split('\t').map(str::to_owned).collect();
            if f[0].ends_with("_sha256") {
                f[1] = digest.clone();
            }
            if f[0] == "vendor_crate" {
                f[3] = digest.clone();
            }
            f.join("\t") + "\n"
        })
        .collect();
    let value = |key: &str| -> String {
        lock.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}\t")).map(str::to_owned))
            .unwrap()
    };
    let case = |name: &str, script: &str, failing: &str| {
        let fx = Fixture::new(&s, name, "");
        put_exec(&fx.root.join("rust/kani/bootstrap.sh"), script);
        put(&fx.root.join("rust/kani.lock"), &lock);
        put(
            &fx.root.join("rust/verus.lock"),
            fs::read(root().join("rust/verus.lock")).unwrap(),
        );
        let prefix = fx.toolchain.join("kani");
        for l in lock.lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f[0].ends_with("_asset") {
                put(&prefix.join("dl").join(f[1]), data);
            }
            if f[0] == "vendor_crate" {
                put(&prefix.join(format!("dl/{}-{}.crate", f[1], f[2])), data);
            }
        }
        put(
            &prefix.join("lock.sha256"),
            format!("{}\n", hex(lock.as_bytes())),
        );
        let tc = fx
            .toolchain
            .join("rustup/toolchains")
            .join(value("bootstrap_rustc_toolchain"))
            .join("bin");
        probe(
            &tc.join("rustc"),
            &value("bootstrap_rustc_version"),
            failing == "bootstrap-rustc",
        );
        put_exec(&tc.join("cargo"), "#!/usr/bin/env bash\nexit 97\n");
        probe(
            &prefix.join("toolchain/bin/rustc"),
            &value("rustc_version"),
            failing == "installed-rustc",
        );
        let id = format!("Kani Rust Verifier {}", value("kani_version"));
        put(
            &prefix.join("wrapper/.crates.toml"),
            format!(
                "\"kani-verifier {} (path+file:///fixture)\" = [\"cargo-kani\", \"kani\"]\n",
                value("kani_version")
            ),
        );
        probe(
            &prefix.join("wrapper/bin/cargo-kani"),
            &format!("{id} (cargo plugin)"),
            failing == "cargo-kani",
        );
        probe(
            &prefix.join("wrapper/bin/kani"),
            &format!("{id} (standalone)"),
            failing == "kani",
        );
        let installed = prefix.join(format!("kani-home/kani-{}", value("kani_version")));
        probe(
            &installed.join("bin/kani-driver"),
            &format!("{id} (standalone)"),
            failing == "kani-driver",
        );
        probe(
            &installed.join("bin/cbmc"),
            &value("cbmc_version"),
            failing == "cbmc",
        );
        probe(
            &installed.join("bin/kissat"),
            &value("kissat_version"),
            failing == "kissat",
        );
        std::os::unix::fs::symlink(prefix.join("toolchain"), installed.join("toolchain")).unwrap();
        fx.command(Path::new("/bin/bash"))
            .arg(fx.root.join("rust/kani/bootstrap.sh"))
            .env("RUSTUP_HOME", fx.toolchain.join("rustup"))
            .output()
            .unwrap()
    };
    let ok = format!("kani: {} ok\n", value("kani_version"));
    let out = case("control", &script, "");
    assert_eq!(out.status.code(), Some(0), "control: {}", show(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout), ok);
    for failing in [
        "bootstrap-rustc",
        "installed-rustc",
        "kani-driver",
        "cargo-kani",
        "kani",
        "cbmc",
        "kissat",
    ] {
        let out = case(failing, &script, failing);
        assert!(
            out.status.code() != Some(0) && !out.stdout.ends_with(ok.as_bytes()),
            "{failing}: a failed version probe passed: {}",
            show(&out)
        );
    }
    let planted = plant(
        &script,
        &[(
            "first_line_is \"$KANI_ID (cargo plugin)\" cargo-kani --version || fail 'final cargo-kani version mismatch'\n",
            "[[ \"$(cargo-kani --version 2>/dev/null || true)\" == \"$KANI_ID (cargo plugin)\" ]] || fail 'final cargo-kani version mismatch'\n",
        )],
    );
    let out = case("planted", &planted, "cargo-kani");
    assert_eq!(
        out.status.code(),
        Some(0),
        "the planted pre-fix bootstrap no longer slips through: {}",
        show(&out)
    );
}

// `just --list` is the gate's CLI help: every public recipe shows one standalone
// sentence (a `[doc("…")]`), never the last line of a longer comment.
fn help_fragments(justfile: &Path) -> Vec<String> {
    let out = Command::new(just())
        .arg("--justfile")
        .arg(justfile)
        .args(["--list", "--unsorted"])
        .output()
        .unwrap();
    assert!(out.status.success(), "just --list: {}", show(&out));
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .skip(1)
        .filter(|line| {
            let doc = line.split_once(" # ").map(|(_, d)| d).unwrap_or("");
            !(doc.starts_with(|c: char| c.is_ascii_uppercase()) && doc.ends_with('.'))
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn recipe_list_gives_every_recipe_a_sentence() {
    let text = justfile();
    let s = scratch("help");
    let put_justfile = |name: &str, body: &str| {
        let path = s.0.join(name).join("justfile");
        put(&path, body);
        path
    };
    let fragments = help_fragments(&put_justfile("control", &text));
    assert!(
        fragments.is_empty(),
        "recipes without a help sentence: {fragments:?}"
    );
    let planted = plant(
        &text,
        &[("[doc(\"Build the release ckc program.\")]\n", "")],
    );
    let fragments = help_fragments(&put_justfile("planted", &planted));
    assert!(
        fragments
            .iter()
            .any(|l| l.split_whitespace().next() == Some("build")),
        "a recipe without its [doc] slipped through: {fragments:?}"
    );
}

// The Rust chain as ruled (`.claude/rules/rust.md`): its steps, their order (a build stands before what
// reads its program), + what the proof step runs: the canary, both crates cleaned, the workspace without a
// selector + under `--no-cheating`, no warning. Written out here, because the parts of `ci-shards` come
// from the recipe's own list.
const CHAIN: &str =
    "fmt-check clippy verify build trust test deny secrets workflows shellcheck eslint";

#[test]
fn the_rust_chain_and_its_proof_step_are_the_ruled_ones() {
    let s = scratch("chain");
    let text = justfile();
    let chain = |text: &str| {
        let steps = text.lines().find_map(|l| l.strip_prefix("RUST_STEPS := "));
        steps.map(|l| l.trim_matches('"').to_owned())
    };
    assert_eq!(chain(&text).as_deref(), Some(CHAIN));
    let gate = "\ngate: (_timed RUST_STEPS + \" mobile check certify\")\n";
    let rust = "\nrust: (_timed RUST_STEPS)\n";
    assert!(text.contains(gate) && text.contains(rust));
    let run = |case: &str, text: &str, says: &str| {
        let fx = Fixture::new(&s, case, text);
        put_exec(
            &fx.mock.join("cargo"),
            &format!(
                "#!/usr/bin/env bash\necho \"cargo $*\" >> \"$MOCK_DATA/log\"\necho '{says}'\n"
            ),
        );
        put_exec(
            &fx.root.join("rust/verus-canary/run.sh"),
            "#!/usr/bin/env bash\necho canary >> \"$MOCK_DATA/log\"\n",
        );
        let out = fx.run("verify", &[]);
        let log = fs::read_to_string(fx.data.join("log")).unwrap();
        (out.status.success(), log)
    };
    let want = "canary
cargo clean -p ckc-spec -p ckc-kernel --locked --offline
cargo verus verify --workspace --locked --offline --fwd-verus-args-to roots -- --no-cheating
";
    let ok = "verification results:: 9 verified, 0 errors";
    assert_eq!(run("control", &text, ok), (true, want.to_owned()));
    let warned = run("warning", &text, "warning: unused proof");
    assert_eq!(warned, (false, want.to_owned()));
    let planted = plant(&text, &[(" roots -- --no-cheating 2>&1", " roots 2>&1")]);
    assert_ne!(run("planted", &planted, ok).1, want);
}

// The gate prints each step's wall-clock + verdict and the run's total (.agent/law/late.md `Gate`):
// `_timed` over two steps (each a mocked nested `just`) prints both step lines + total; each line
// is kept without its trailing `<s> s`.
fn time_lines(out: &Output) -> Vec<String> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.starts_with("time: "))
        .map(|l| {
            let (what, seconds) = l.strip_suffix(" s").unwrap().rsplit_once(' ').unwrap();
            seconds.parse::<u64>().expect("whole seconds");
            what.to_owned()
        })
        .collect()
}

fn timed_lines(s: &Scratch, case: &str, justfile: &str) -> Vec<String> {
    let fx = Fixture::new(s, case, justfile);
    put_exec(&fx.mock.join("just"), "#!/usr/bin/env bash\nexit 0\n");
    let out = fx.run("_timed", &["fmt-check clippy"]);
    assert_eq!(out.status.code(), Some(0), "{case}: {}", show(&out));
    time_lines(&out)
}

#[test]
fn gate_steps_print_their_wall_clock() {
    let s = scratch("timed");
    let text = justfile();
    let want = ["time: fmt-check ok", "time: clippy ok", "time: total ok"];
    assert_eq!(timed_lines(&s, "control", &text), want);
    let planted = plant(
        &text,
        &[(
            "    echo \"time: total $verdict $((SECONDS - start)) s\"\n",
            "",
        )],
    );
    assert_ne!(
        timed_lines(&s, "planted", &planted),
        want,
        "a missing total line slipped through"
    );
    // A failing step still ends the run with its total, both red, and the run keeps the step's rc.
    let fx = Fixture::new(&s, "failing", &text);
    put_exec(&fx.mock.join("just"), "#!/usr/bin/env bash\nexit 7\n");
    let out = fx.run("_timed", &["fmt-check clippy"]);
    assert_eq!(out.status.code(), Some(7), "failing: {}", show(&out));
    assert_eq!(
        time_lines(&out),
        ["time: fmt-check red", "time: total red"],
        "failing: {}",
        show(&out)
    );
    // Outside any repository (the fixture's git ceiling) the ledger is off, said once.
    assert!(
        String::from_utf8_lossy(&out.stdout).starts_with("ledger: off (no git repository"),
        "failing: {}",
        show(&out)
    );
}

// A fixture holding its own repository: the justfile + a .gitignore of the fixture's working
// directories, committed. The step ledger's default home = <root>/.git/ckc-gate-ledger.tsv.
fn ledger_fixture(s: &Scratch, case: &str, justfile: &str) -> Fixture {
    let fx = Fixture::new(s, case, justfile);
    put(
        &fx.root.join(".gitignore"),
        "/data/\n/mock/\n/tmp/\n/toolchain/\n/origin.git/\n",
    );
    fx.git(&["init", "-q", "-b", "main"]);
    fx.git(&["add", "justfile", ".gitignore"]);
    fx.git(&["commit", "-q", "-m", "fixture"]);
    fx
}

fn ledger_rows(fx: &Fixture) -> Vec<Vec<String>> {
    fs::read_to_string(fx.root.join(".git/ckc-gate-ledger.tsv"))
        .unwrap_or_default()
        .lines()
        .skip(1)
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const LEDGER_HEADER: &str = "date\ttree\tstep\tseconds\tverdict\tclass\tnote\n";

// Every `_timed` run appends one row per step (.agent/law/late.md `Gate` command: date, tree,
// step, wall-clock, verdict) + prints it as a `gate-ledger` line. The tree = the working tree's
// own id: HEAD's when clean; a dirty tree's id = the tree of the commit that records that content
// (an oracle independent of the recipe's scratch index).
#[test]
fn gate_steps_append_ledger_rows() {
    let s = scratch("ledger-rows");
    let text = justfile();
    let run = |fx: &Fixture, rc: u8| {
        put_exec(
            &fx.mock.join("just"),
            &format!("#!/usr/bin/env bash\nexit {rc}\n"),
        );
        fx.run("_timed", &["fmt-check clippy"])
    };
    let fx = ledger_fixture(&s, "control", &text);
    let clean = fx.git(&["rev-parse", "HEAD^{tree}"]).trim().to_owned();
    let out = run(&fx, 0);
    assert_eq!(out.status.code(), Some(0), "control: {}", show(&out));
    let rows = ledger_rows(&fx);
    let cells = |rows: &[Vec<String>]| -> Vec<(String, String, String, String, String)> {
        rows.iter()
            .map(|r| {
                assert_eq!(r.len(), 7, "row {r:?}");
                r[3].parse::<u64>().expect("whole seconds");
                (
                    r[1].clone(),
                    r[2].clone(),
                    r[4].clone(),
                    r[5].clone(),
                    r[6].clone(),
                )
            })
            .collect()
    };
    let row = |tree: &str, step: &str, v: &str, c: &str| {
        (tree.into(), step.into(), v.into(), c.into(), "-".into())
    };
    assert_eq!(
        cells(&rows),
        [
            row(&clean, "fmt-check", "ok", "-"),
            row(&clean, "clippy", "ok", "-")
        ],
        "control: {}",
        show(&out)
    );
    assert!(
        fs::read_to_string(fx.root.join(".git/ckc-gate-ledger.tsv"))
            .unwrap()
            .starts_with(LEDGER_HEADER)
    );
    let printed: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix("gate-ledger\t"))
        .map(str::to_owned)
        .collect();
    assert_eq!(
        printed,
        rows.iter().map(|r| r.join("\t")).collect::<Vec<_>>(),
        "printed rows"
    );
    let printed = format!("\n{}", String::from_utf8_lossy(&out.stdout));
    for r in &rows {
        let line = format!("\ntime: {} {} {} s\n", r[2], r[4], r[3]);
        assert!(printed.contains(&line), "{line}");
    }
    // A dirty tree (an untracked file) + a red step: one red row, unclassified, counted.
    put(&fx.root.join("extra.txt"), "extra\n");
    let out = run(&fx, 7);
    assert_eq!(out.status.code(), Some(7), "dirty: {}", show(&out));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("ledger: 1 unclassified red rows"),
        "dirty: {}",
        show(&out)
    );
    let rows = ledger_rows(&fx);
    assert_eq!(rows.len(), 3, "dirty: {rows:?}");
    let dirty = rows[2][1].clone();
    assert_ne!(dirty, clean, "a dirty tree recorded HEAD's tree");
    assert_eq!(
        cells(&rows[2..]),
        [row(&dirty, "fmt-check", "red", "unclassified")]
    );
    fx.git(&["add", "extra.txt"]);
    fx.git(&["commit", "-q", "-m", "extra"]);
    assert_eq!(fx.git(&["rev-parse", "HEAD^{tree}"]).trim(), dirty);
    // A ledger that takes no row: the run is red though its steps are green, + a red step keeps its rc.
    for (rc, want) in [(0, 2), (7, 7)] {
        let fx = Fixture::new(&s, &format!("unwritable-{rc}"), &text);
        put_exec(
            &fx.mock.join("just"),
            &format!("#!/usr/bin/env bash\nexit {rc}\n"),
        );
        let mut command = fx.command(&just());
        command
            .arg("--justfile")
            .arg(fx.root.join("justfile"))
            .args(["_timed", "fmt-check"])
            .env("CKC_GATE_LEDGER", fx.root.join("absent/ledger.tsv"));
        let out = command.output().unwrap();
        assert_eq!(out.status.code(), Some(want), "unwritable: {}", show(&out));
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("time: total red "),
            "unwritable: {}",
            show(&out)
        );
    }
    // Planted: the append removed (rows printed, none kept); the tree read from HEAD alone.
    let fx = ledger_fixture(
        &s,
        "planted-append",
        &plant(
            &text,
            &[(
                "        if [ -n \"$ledger\" ]; then { flock 9 && printf '%s\\n' \"$row\" >> \"$ledger\"; } 9>> \"$ledger.lock\" || kept=no; fi\n",
                "",
            )],
        ),
    );
    run(&fx, 0);
    assert!(
        ledger_rows(&fx).is_empty(),
        "a run without its rows slipped through"
    );
    let head_tree = "    if idx=$(git -C \"{{ ROOT }}\" rev-parse --path-format=absolute --git-path index 2>/dev/null); then";
    let fx = ledger_fixture(
        &s,
        "planted-tree",
        &plant(
            &text,
            &[(
                head_tree,
                "    tree=$(git -C \"{{ ROOT }}\" rev-parse \"HEAD^{tree}\")\n    if false; then",
            )],
        ),
    );
    put(&fx.root.join("extra.txt"), "extra\n");
    run(&fx, 0);
    let planted_clean = fx.git(&["rev-parse", "HEAD^{tree}"]).trim().to_owned();
    assert_eq!(
        ledger_rows(&fx)[0][1],
        planted_clean,
        "the plant must record HEAD's tree for a dirty tree, which the dirty assertion refuses"
    );
}

// `ledger-classify` rules one red row (.agent/law/late.md `Gate` usefulness): class + note
// written in place; a green row, the header, a row past the end, an unknown class and a note
// holding a tab are refused with the ledger unchanged.
#[test]
fn ledger_classify_rules_red_rows_alone() {
    let s = scratch("ledger-classify");
    let text = justfile();
    let seed = format!(
        "{LEDGER_HEADER}2026-11-04T10:00:00Z\tt1\tclippy\t30\tok\t-\t-\n2026-11-04T10:00:00Z\tt1\ttest\t90\tred\tunclassified\t-\n"
    );
    let case = |name: &str, justfile: &str, args: &[&str]| {
        let fx = ledger_fixture(&s, name, justfile);
        put(&fx.root.join(".git/ckc-gate-ledger.tsv"), &seed);
        let out = fx.run("ledger-classify", args);
        let after = fs::read_to_string(fx.root.join(".git/ckc-gate-ledger.tsv")).unwrap();
        (out, after)
    };
    let (out, after) = case(
        "control",
        &text,
        &["3", "flake", "passes on rerun, tree t1"],
    );
    assert_eq!(out.status.code(), Some(0), "control: {}", show(&out));
    assert_eq!(
        after,
        seed.replace(
            "red\tunclassified\t-\n",
            "red\tflake\tpasses on rerun, tree t1\n"
        )
    );
    for (name, args) in [
        ("green", ["2", "product", "x"]),
        ("header", ["1", "product", "x"]),
        ("past-end", ["4", "product", "x"]),
        ("class", ["3", "bogus", "x"]),
        ("tab", ["3", "product", "a\tb"]),
    ] {
        let (out, after) = case(name, &text, &args);
        assert_eq!(out.status.code(), Some(2), "{name}: {}", show(&out));
        assert_eq!(after, seed, "{name}: ledger changed");
    }
    // Planted: the red-row guard removed → a green row takes a class.
    let guard = "    [ \"$(awk -F'\\t' -v n=\"$line\" 'NR == n {print $5}' \"$l\")\" = red ] || { echo \"ledger-classify: line $line is not a red row\" >&2; exit 2; }\n";
    let (out, _) = case(
        "planted",
        &plant(&text, &[(guard, "")]),
        &["2", "product", "x"],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "the planted guard-free recipe must classify a green row: {}",
        show(&out)
    );
}

// `ledger-import` appends the `gate-ledger` rows of a log the ledger lacks (a pool run's rows),
// keyed on date + tree + step: a second import appends nothing; a log named `name=value` (an awk
// assignment operand) still imports. `ledger` then lists the unclassified red row + one summary line
// per step.
#[test]
fn ledger_import_is_idempotent() {
    let s = scratch("ledger-import");
    let text = justfile();
    let log = "gate: fmt ok\ntime: fmt-check ok 3 s\ngate-ledger\t2026-11-04T11:00:00Z\tt2\tfmt-check\t3\tok\t-\t-\ngate-ledger\t2026-11-04T11:00:00Z\tt2\tclippy\t40\tred\tunclassified\t-\ntime: total red 43 s\n";
    let case = |name: &str, justfile: &str| {
        let fx = ledger_fixture(&s, name, justfile);
        put(&fx.root.join("pool=run.log"), log);
        let first = fx.run("ledger-import", &["pool=run.log"]);
        let second = fx.run("ledger-import", &["pool=run.log"]);
        (fx, first, second)
    };
    let (fx, first, second) = case("control", &text);
    assert_eq!(first.status.code(), Some(0), "first: {}", show(&first));
    assert!(String::from_utf8_lossy(&first.stdout).contains("ledger: imported 2 rows"));
    assert!(String::from_utf8_lossy(&second.stdout).contains("ledger: imported 0 rows"));
    let ledger = fs::read_to_string(fx.root.join(".git/ckc-gate-ledger.tsv")).unwrap();
    assert_eq!(
        ledger,
        format!(
            "{LEDGER_HEADER}2026-11-04T11:00:00Z\tt2\tfmt-check\t3\tok\t-\t-\n2026-11-04T11:00:00Z\tt2\tclippy\t40\tred\tunclassified\t-\n"
        )
    );
    let shown = fx.run("ledger", &[]);
    let shown = String::from_utf8_lossy(&shown.stdout);
    let lines: Vec<&str> = shown.lines().skip(1).collect();
    assert_eq!(
        lines,
        [
            "unclassified: line 3: 2026-11-04T11:00:00Z\tt2\tclippy\t40\tred\tunclassified\t-",
            "step: fmt-check runs 1, 3 s, red 0 (product 0, sole 0, gate 0, flake 0, planted 0, unclassified 0)",
            "step: clippy runs 1, 40 s, red 1 (product 0, sole 0, gate 0, flake 0, planted 0, unclassified 1)",
        ]
    );
    // Planted: the key check removed → the second import appends both rows again.
    let (fx, _, _) = case(
        "planted",
        &plant(&text, &[(" && !(($2 FS $3 FS $4) in seen)", "")]),
    );
    let ledger = fs::read_to_string(fx.root.join(".git/ckc-gate-ledger.tsv")).unwrap();
    assert_eq!(
        ledger.lines().count(),
        5,
        "the planted key-free import must duplicate the rows"
    );
}

// CI runs the gate in parts (contract inc D7 + D8): `just ci-shards` names them, ci.yml starts a job
// for each. The parts' steps = the gate's; the corpus parts start the `ckc` commands of `check` +
// `certify`, where `ckc check` stands for its parts.
struct Parts {
    steps: Vec<String>,
    commands: Vec<String>,
}
// The gate's own list + the commands of its two corpus recipes, then the same of the parts.
fn gate_and_parts(s: &Scratch, case: &str, text: &str) -> (Parts, Parts) {
    let fx = Fixture::new(s, case, text);
    put_exec(
        &fx.mock.join("ckc"),
        "#!/usr/bin/env bash\necho \"$* memo=${CKC_MEMO-unset}\" >> \"$MOCK_DATA/ckc.log\"\n",
    );
    put_exec(&fx.root.join(".agent/spec-lint"), "#!/usr/bin/env bash\n");
    for id in ["alpha", "beta"] {
        put(&fx.root.join(format!("guidelines/{id}/ace/doc.ace")), "x");
    }
    // Stable output is measured against the index.
    fx.git(&["init", "-q"]);
    fx.git(&["add", "guidelines"]);
    let start = |recipe: &str, args: &[&str], memo: Option<&str>| {
        fs::remove_file(fx.data.join("ckc.log")).ok();
        let mut command = fx.command(&just());
        command
            .arg("--justfile")
            .arg(fx.root.join("justfile"))
            .arg(recipe)
            .args(args);
        if let Some(memo) = memo {
            command.env("CKC_MEMO", memo);
        }
        let out = command.output().unwrap();
        assert!(out.status.success(), "{case} {recipe}: {}", show(&out));
        (
            String::from_utf8(out.stdout).unwrap(),
            fs::read_to_string(fx.data.join("ckc.log")).unwrap_or_default(),
        )
    };
    let steps = text
        .lines()
        .find_map(|l| l.strip_prefix("RUST_STEPS := \"")?.strip_suffix('"'))
        .expect("RUST_STEPS shape");
    let gate = text
        .lines()
        .find_map(|l| l.strip_prefix("gate: (_timed RUST_STEPS + \""))
        .and_then(|l| l.strip_suffix("\")"))
        .expect("gate recipe shape");
    let (corpus, rust): (Vec<_>, Vec<_>) = steps
        .split_whitespace()
        .chain(gate.split_whitespace())
        .map(str::to_owned)
        .partition(|step| ["check", "certify"].contains(&step.as_str()));
    assert_eq!(corpus, ["check", "certify"]);
    // The gate repeats no run, whatever its caller exports.
    let mut whole = String::new();
    for recipe in ["check", "certify"] {
        whole += &start(recipe, &[], Some("/elsewhere")).1;
    }
    let mut commands: Vec<String> = whole
        .lines()
        .flat_map(|l| match l {
            "check memo=unset" => vec![
                "check combination alpha beta".to_owned(),
                "check guideline alpha".to_owned(),
                "check guideline beta".to_owned(),
            ],
            other => vec![other.replace(" memo=unset", "")],
        })
        .collect();
    let field = |json: &str, query: &str| {
        put(&fx.data.join("shards.json"), json);
        let out = Command::new("jq")
            .args(["-r", query])
            .arg(fx.data.join("shards.json"))
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", show(&out));
        String::from_utf8(out.stdout).unwrap()
    };
    let (shards, _) = start("ci-shards", &[], None);
    let mut parts = Parts {
        steps: field(&shards, ".rust[].steps")
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
        commands: vec![],
    };
    for run in field(&shards, ".corpus[].run").lines() {
        let words: Vec<&str> = run.split_whitespace().collect();
        // ci.yml empties the memo; a workstation's default sits in the build directory.
        let (_, cold) = start(words[0], &words[1..], Some(""));
        let (_, own) = start(words[0], &words[1..], None);
        let default = format!(" memo={}", fx.root.join("rust/target/ckc-memo").display());
        assert_eq!(own, cold.replace(" memo=", &default), "{case} {run}");
        parts
            .commands
            .extend(cold.lines().map(|l| l.replace(" memo=", "")));
    }
    let mut gate = Parts {
        steps: rust,
        commands: vec![],
    };
    commands.sort();
    parts.commands.sort();
    parts.steps.sort();
    gate.steps.sort();
    gate.commands = commands;
    (gate, parts)
}

// The byte-stability of the corpus recipes covers the file inventory: a compiler that changes a tracked
// product or writes one more file reds both, whatever an untracked file means to `git diff`.
#[test]
fn corpus_recipes_refuse_changed_and_new_products() {
    let s = scratch("stable");
    let text = justfile();
    let run = |case: &str, text: &str, recipe: &[&str], write: &str| {
        let fx = Fixture::new(&s, case, text);
        if case.ends_with("unread") {
            let git = "[ \"$1\" != diff ] || exit 128; exec /usr/bin/git \"$@\"";
            put_exec(
                &fx.mock.join("git"),
                &format!("#!/usr/bin/env bash\n{git}\n"),
            );
        }
        let ckc = format!(
            "#!/usr/bin/env bash\n[ \"$1\" != compile ] || echo new > 'guidelines/alpha/{write}'\n"
        );
        put_exec(&fx.mock.join("ckc"), &ckc);
        put_exec(&fx.root.join(".agent/spec-lint"), "#!/usr/bin/env bash\n");
        put(&fx.root.join("guidelines/alpha/pl/a.pl"), "new\n");
        put(&fx.root.join("guidelines/alpha/ace/a.ace"), "old\n");
        fx.git(&["init", "-q"]);
        fx.git(&["add", "guidelines"]);
        fx.run(recipe[0], &recipe[1..]).status.code()
    };
    for (name, recipe) in [("check", &["check"][..]), ("part", &["guideline", "alpha"])] {
        for (kind, write, rc) in [
            ("same", "pl/a.pl", 0),
            ("changed", "ace/a.ace", 1),
            ("new", "pl/b.pl", 1),
            // A comparison that git cannot make is none.
            ("unread", "pl/a.pl", 128),
        ] {
            let case = format!("{name}-{kind}");
            assert_eq!(run(&case, &text, recipe, write), Some(rc), "{case}");
        }
    }
    let planted = plant(
        &text,
        &[(
            " && git ls-files --others --exclude-standard -- guidelines/)",
            ")",
        )],
    );
    assert_eq!(run("planted", &planted, &["check"], "pl/b.pl"), Some(0));
}

// One argument = one guideline id: a name that holds a space reaches the check whole, which refuses it.
#[test]
fn combination_passes_each_id_whole() {
    let s = scratch("combination-ids");
    let text = justfile();
    let ids = |case: &str, text: &str| {
        let fx = Fixture::new(&s, case, text);
        let log = "[ \"$1\" != check ] || printf '%s\\n' \"${@:3}\" > \"$MOCK_DATA/ids\"";
        put_exec(
            &fx.mock.join("ckc"),
            &format!("#!/usr/bin/env bash\n{log}\n"),
        );
        put_exec(&fx.root.join(".agent/spec-lint"), "#!/usr/bin/env bash\n");
        let out = fx.run("combination", &["alpha beta", "gamma"]);
        assert!(out.status.success(), "{case}: {}", show(&out));
        fs::read_to_string(fx.data.join("ids")).unwrap()
    };
    assert_eq!(ids("control", &text), "alpha beta\ngamma\n");
    let planted = plant(
        &text,
        &[(
            "check combination \"$@\"\n",
            "check combination {{ ids }}\n",
        )],
    );
    assert_eq!(ids("planted", &planted), "alpha\nbeta\ngamma\n");
}

// The late mutants grade the program of this tree: a build that fails ends the recipe before a stale
// binary answers for it.
#[test]
fn late_mutants_stop_at_a_failed_build() {
    let s = scratch("late-build");
    let text = justfile();
    let run = |case: &str, text: &str| {
        let fx = Fixture::new(&s, case, text);
        put_exec(
            &fx.mock.join("just"),
            "#!/usr/bin/env bash\n[ \"$1\" != build ] || exit 23\n",
        );
        put_exec(
            &fx.root.join("rust/target/release/ckc"),
            "#!/usr/bin/env bash\necho run >> \"$MOCK_DATA/stale\"\nexit 1\n",
        );
        put(
            &fx.root.join("tests/check-mutants/late.tsv"),
            "name\trc\nnonfinite-anchor\t1\n",
        );
        put(
            &fx.root
                .join("tests/check-mutants/late/nonfinite-anchor.expect"),
            "x\n",
        );
        put(
            &fx.root
                .join("tests/queries/green/trace-direct-rejects/trace-reject/result-shape.answers"),
            "result(bogus)\n",
        );
        fx.git(&["init", "-q"]);
        fx.git(&["add", "tests"]);
        fx.git(&["commit", "-q", "-m", "fixture"]);
        let mut command = fx.command(&just());
        command
            .arg("--justfile")
            .arg(fx.root.join("justfile"))
            .arg("late-mutants")
            .env_remove("CKC_BIN");
        let out = command.output().unwrap();
        (
            out.status.code(),
            fx.data.join("stale").exists(),
            show(&out),
        )
    };
    let (rc, ran, said) = run("control", &text);
    assert!(rc != Some(0) && !ran, "{said}");
    let planted = plant(
        &text,
        &[(
            "late-mutants:\n    #!/usr/bin/env bash\n    set -euo",
            "late-mutants:\n    #!/usr/bin/env bash\n    set -uo",
        )],
    );
    let (_, ran, said) = run("planted", &planted);
    assert!(ran, "a stale binary no longer slips through: {said}");
}

#[test]
fn ci_parts_run_what_the_gate_runs() {
    let text = justfile();
    let s = scratch("ci-parts");
    let (gate, parts) = gate_and_parts(&s, "control", &text);
    assert_eq!(gate.steps, parts.steps);
    assert_eq!(gate.commands, parts.commands);
    assert!(gate.commands.contains(&"certify beta".to_owned()));
    for (case, from, to) in [
        (
            "guideline",
            "    for g in guidelines/*/; do basename",
            "    for g in guidelines/a*/; do basename",
        ),
        ("certifier", "    \"$bin\" certify \"$id\"\n", ""),
        (
            "pages",
            "    \"$bin\" check combination \"$@\"\n    \"$bin\" ui check\n",
            "    \"$bin\" check combination \"$@\"\n",
        ),
        ("step", "grep -vx verify", "grep -vxE 'verify|deny'"),
    ] {
        let (gate, parts) = gate_and_parts(&s, case, &plant(&text, &[(from, to)]));
        assert!(
            gate.steps != parts.steps || gate.commands != parts.commands,
            "a CI part without its {case} slipped through"
        );
    }
}

// What ci.yml leaves out of the parts: each job takes its list from `ci-shards`, starts the part it
// is given, repeats no run from a memo + fails with it.
fn ci_gaps(ci: &str) -> Vec<String> {
    let job = |id: &str| {
        let from = ci.find(&format!("\n  {id}:\n")).map_or(ci.len(), |i| i + 1);
        let rest = &ci[from..];
        let end = rest
            .match_indices("\n  ")
            .map(|(i, _)| i + 1)
            .find(|&i| i > 1 && !rest[i + 2..].starts_with([' ', '#']))
            .unwrap_or(rest.len());
        rest[..end]
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let wanted = [
        ("setup", "shards=$(just ci-shards)"),
        ("setup", "rust: ${{ steps.shards.outputs.rust }}"),
        ("setup", "corpus: ${{ steps.shards.outputs.corpus }}"),
        ("rust", "shard: ${{ fromJSON(needs.setup.outputs.rust) }}"),
        ("rust", "name: ${{ matrix.shard.name }}"),
        ("rust", "STEPS: ${{ matrix.shard.steps }}"),
        ("rust", "run: just _timed \"$STEPS\""),
        (
            "corpus",
            "shard: ${{ fromJSON(needs.setup.outputs.corpus) }}",
        ),
        ("corpus", "name: ${{ matrix.shard.name }}"),
        ("corpus", "SHARD: ${{ matrix.shard.run }}"),
        ("corpus", "just \"${shard[@]}\""),
        ("corpus", "CKC_MEMO: \"\""),
        ("corpus", "fetch-depth: 0"),
        ("corpus", "git status --porcelain"),
        (
            "corpus",
            "da2cb6ad175bc966de5e79c6e16777f8a98b610c2424a894132df2815be50677",
        ),
    ];
    let mut out: Vec<String> = wanted
        .iter()
        .filter(|(id, text)| !job(id).contains(text))
        .map(|(id, text)| format!("{id}: {text}"))
        .collect();
    for id in ["setup", "rust", "corpus"] {
        for tolerated in ["continue-on-error", "exclude:", "|| true"] {
            if job(id).contains(tolerated) {
                out.push(format!("{id}: {tolerated}"));
            }
        }
        // A step or job that a condition skips leaves its job green: the job's own trigger + the one
        // step that a cache hit makes needless.
        let allowed = [
            (
                String::new(),
                "github.event_name != 'schedule' && github.event_name != 'workflow_dispatch'",
            ),
            (
                "Install SWI-Prolog build dependencies".into(),
                "steps.swipl-cache.outputs.cache-hit != 'true'",
            ),
        ];
        let mut step = String::new();
        for line in job(id).lines() {
            let entry = line.trim_start();
            if let Some(head) = entry
                .strip_prefix("- ")
                .filter(|_| line.starts_with("      - "))
            {
                step = head.strip_prefix("name: ").unwrap_or(head).into();
            }
            let key = entry.trim_start_matches("- ").split_once(':');
            let key = key.map(|(k, v)| (k.trim_matches(['"', '\'']), v.trim()));
            if let Some(("if", condition)) = key
                && !allowed.contains(&(step.clone(), condition))
            {
                out.push(format!("{id}: {step}: if: {condition}"));
            }
        }
    }
    out
}

#[test]
fn ci_starts_every_part() {
    let ci = fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    assert_eq!(ci_gaps(&ci), Vec::<String>::new());
    for (from, to, gap) in [
        (
            "just _timed \"$STEPS\"",
            "just build",
            "rust: run: just _timed \"$STEPS\"",
        ),
        ("CKC_MEMO: \"\"", "OTHER: \"\"", "corpus: CKC_MEMO: \"\""),
        (
            "      matrix:\n        shard: ${{ fromJSON(needs.setup.outputs.corpus) }}\n",
            "      matrix:\n        shard: ${{ fromJSON(needs.setup.outputs.corpus) }}\n    continue-on-error: true\n",
            "corpus: continue-on-error",
        ),
        (
            "      - name: Rust chain part\n",
            "      - name: Rust chain part\n        if: false\n",
            "rust: Rust chain part: if: false",
        ),
        (
            "      - name: Rust chain part\n",
            "      - name: Rust chain part\n        if: steps.swipl-cache.outputs.cache-hit != 'true'\n",
            "rust: Rust chain part: if: steps.swipl-cache.outputs.cache-hit != 'true'",
        ),
        (
            "      - name: Corpus part\n",
            "      - name: Corpus part\n        \"if\": false\n",
            "corpus: Corpus part: if: false",
        ),
    ] {
        assert_eq!(ci.matches(from).count(), 1, "{from}");
        assert_eq!(
            ci_gaps(&ci.replace(from, to)),
            [gap],
            "{gap} slipped through"
        );
    }
}

// Mock gh for `just ci`: run 4242, its record state.json; the first read of the jobs answers
// jobs-early.json (GitHub still holding the check job's end as 0001-01-01 after the run's end), later
// ones jobs.json. The calls numbered in `refused` (from, to) fail as GitHub's API limit does. Line n
// of `watch` = the n-th watch: `early` returns 0 while the run goes on, `fails` ends 1 over a run that
// concluded success, `red` returns 0 over a run that concluded failure; no line = the run ends green.
// gh's embedded jq refuses `fromdate` on that zero time (gh 2.102.1: `strptime(...) cannot be
// applied to: string ("0001-01-01T00:00:00Z")`), which system jq accepts: the mock's `fromdate`
// raises that error.
const GH_CI: &str = r#"#!/usr/bin/env bash
c=$(( $(cat "$MOCK_DATA/calls" 2>/dev/null || echo 0) + 1 )); echo "$c" > "$MOCK_DATA/calls"
read -r from to < "$MOCK_DATA/refused"
if [ "$c" -ge "$from" ] && [ "$c" -le "$to" ]; then
    echo "failed to get run: HTTP 403: API rate limit exceeded for user ID 1" >&2; exit 1
fi
case "$1 $2" in
    "run list") echo 4242 ;;
    "run watch")
        w=$(( $(cat "$MOCK_DATA/watches" 2>/dev/null || echo 0) + 1 )); echo "$w" > "$MOCK_DATA/watches"
        kind=$(sed -n "$w"p "$MOCK_DATA/watch"); [ "$kind" != early ] || exit 0
        end=success; [ "$kind" != red ] || end=failure
        echo "{\"status\":\"completed\",\"conclusion\":\"$end\"}" > "$MOCK_DATA/state.json"
        [ "$kind" != fails ] ;;
    "run view")
        case " $* " in *" --log-failed "*) echo "check: planted failure"; exit 0 ;; esac
        q=; while [ "$#" -gt 0 ]; do [ "$1" = -q ] && q=$2; shift; done
        case "$q" in
            *.jobs*)
                n=$(( $(cat "$MOCK_DATA/views" 2>/dev/null || echo 0) + 1 )); echo "$n" > "$MOCK_DATA/views"
                f="$MOCK_DATA/jobs.json"; [ "$n" = 1 ] && f="$MOCK_DATA/jobs-early.json" ;;
            *) f="$MOCK_DATA/state.json" ;;
        esac
        jq -r "def fromdate: if startswith(\"0001-\") then error(\"strptime(%Y-%m-%dT%H:%M:%S%z) cannot be applied to: \\(.)\")
            else strptime(\"%Y-%m-%dT%H:%M:%SZ\") | mktime end; $q" "$f" ;;
    *) echo "mock gh: $*" >&2; exit 97 ;;
esac
"#;

#[test]
fn ci_waits_for_every_job_end_before_its_timings() {
    let s = scratch("ci-timing");
    let text = justfile();
    let job = |name: &str, done: bool, secs: u32| {
        let (status, conclusion, end) = if done {
            (
                "completed",
                "success",
                format!("2026-10-27T10:{:02}:{:02}Z", secs / 60, secs % 60),
            )
        } else {
            ("in_progress", "", "0001-01-01T00:00:00Z".to_owned())
        };
        format!(
            r#"{{"name":"{name}","status":"{status}","conclusion":"{conclusion}","startedAt":"2026-10-27T10:00:00Z","completedAt":"{end}"}}"#
        )
    };
    let jobs = |combination_done: bool| {
        format!(
            r#"{{"jobs":[{},{},{},{},{{"name":"kani","status":"completed","conclusion":"skipped","startedAt":"0001-01-01T00:00:00Z","completedAt":"0001-01-01T00:00:00Z"}}]}}"#,
            job("setup", true, 40),
            job("rust", true, 60),
            job("combination", combination_done, 120),
            job("guideline fx", true, 30)
        )
    };
    // `last` = the jobs as each read after the first one sees them; `refused` = the first + last of
    // the calls that GitHub refuses; `watch` = how each watch ends (GH_CI).
    let watched = |name: &str, justfile: &str, last: &str, refused: (u32, u32), watch: &str| {
        let fx = Fixture::new(&s, name, justfile);
        put_exec(&fx.mock.join("gh"), GH_CI);
        put_exec(&fx.mock.join("sleep"), "#!/usr/bin/env bash\n");
        put_exec(
            &fx.mock.join("just"),
            "#!/usr/bin/env bash\n[ \"$*\" = ci-shards ] || exit 96\necho '{\"rust\":[{\"name\":\"rust\"}],\"corpus\":[{\"name\":\"combination\"},{\"name\":\"guideline fx\"}]}'\n",
        );
        put(&fx.data.join("jobs-early.json"), jobs(false));
        put(&fx.data.join("jobs.json"), last);
        put(
            &fx.data.join("state.json"),
            r#"{"status":"in_progress","conclusion":""}"#,
        );
        let (from, to) = refused;
        put(&fx.data.join("refused"), format!("{from} {to}\n"));
        put(&fx.data.join("watch"), watch);
        put(
            &fx.root.join(".gitignore"),
            "/data/\n/mock/\n/tmp/\n/toolchain/\n/origin.git/\n",
        );
        fx.git(&["init", "-q", "-b", "main"]);
        fx.git(&["add", "justfile", ".gitignore"]);
        fx.git(&["commit", "-q", "-m", "fixture"]);
        fx.git(&["init", "-q", "--bare", "origin.git"]);
        fx.git(&["remote", "add", "origin", "origin.git"]);
        // A linked worktree often stands on no branch: a new `ci/<unit>` then needs its full name.
        fx.git(&["checkout", "-q", "--detach"]);
        let out = fx.run("ci", &["dq13"]);
        (out, fx)
    };
    let case = |name: &str, justfile: &str, ends: bool, refused: (u32, u32)| {
        watched(name, justfile, &jobs(ends), refused, "")
    };
    let (out, fx) = case("control", &text, true, (0, 0));
    assert_eq!(out.status.code(), Some(0), "control: {}", show(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let times: Vec<&str> = stdout.lines().filter(|l| l.starts_with("time: ")).collect();
    assert_eq!(
        times,
        [
            "time: setup success 40 s",
            "time: rust success 60 s",
            "time: combination success 120 s",
            "time: guideline fx success 30 s"
        ],
        "control: {}",
        show(&out)
    );
    assert!(stdout.ends_with("gate: ci ok\n"), "control: {}", show(&out));
    assert!(
        fx.git(&["--git-dir", "origin.git", "branch", "--list", "ci/dq13"])
            .is_empty()
    );
    // One step-ledger row per graded job (skipped kani none), on the pushed tree.
    let tree = fx.git(&["rev-parse", "HEAD^{tree}"]).trim().to_owned();
    let rows: Vec<String> = ledger_rows(&fx)
        .iter()
        .map(|r| format!("{} {} {} {} {}", r[1] == tree, r[2], r[3], r[4], r[5]))
        .collect();
    assert_eq!(
        rows,
        [
            "true ci:setup 40 ok -",
            "true ci:rust 60 ok -",
            "true ci:combination 120 ok -",
            "true ci:guideline fx 30 ok -"
        ],
        "control: {}",
        show(&out)
    );
    let short = plant(&text, &[("HEAD:refs/heads/$b", "HEAD:$b")]);
    let (out, _) = case("planted-refspec", &short, true, (0, 0));
    assert_ne!(
        out.status.code(),
        Some(0),
        "a detached push of a short name slipped through"
    );
    let names = "jq -r '.[][].name' <<< \"$shards\"";
    let (out, _) = case(
        "planted-names",
        &plant(&text, &[(names, "false")]),
        true,
        (0, 0),
    );
    assert!(
        !out.status.success() && !show(&out).contains("gate: ci ok"),
        "an unread list of the expected jobs passed: {}",
        show(&out)
    );
    let append = "        { flock 9; printf '%s\\n' \"$row\" >> \"$l\"; } 9>> \"$l.lock\"\n";
    let (out, fx) = case(
        "planted-ledger",
        &plant(&text, &[(append, "")]),
        true,
        (0, 0),
    );
    assert_eq!(out.status.code(), Some(0), "planted-ledger: {}", show(&out));
    assert!(
        ledger_rows(&fx).is_empty(),
        "a CI run without its ledger rows slipped through"
    );
    // The pre-fix recipe read the jobs once, right after `run watch` returned.
    let fixed = &text[text
        .find("    # GitHub can still record a finished job's end")
        .unwrap()
        ..text
            .find("    if [ \"$rc\" -ne 0 ]; then\n        gh run view")
            .unwrap()];
    let planted = plant(
        &text,
        &[(
            fixed,
            "    gh run view \"$id\" --json jobs -q '.jobs[] | select(.conclusion != \"skipped\")\n        | \"time: \\(.name) \\(.conclusion) \\((.completedAt | fromdate) - (.startedAt | fromdate)) s\"'\n",
        )],
    );
    let (out, _) = case("planted", &planted, true, (0, 0));
    assert_ne!(
        out.status.code(),
        Some(0),
        "the pre-fix single read slipped through: {}",
        show(&out)
    );
    // Refused reads end nothing, wherever they fall; a recipe that asks once is stopped by them.
    let asks = "for i in $(seq 70); do gh run view \"$id\" \"$@\" && return; [ \"$i\" = 70 ] || sleep 60; done";
    let once = plant(&text, &[(asks, "gh run view \"$id\" \"$@\" && return")]);
    for from in 1..=7 {
        let refused = (from, from + 2);
        let (out, _) = case(&format!("refused-{from}"), &text, true, refused);
        assert_eq!(out.status.code(), Some(0), "{from}: {}", show(&out));
        assert!(String::from_utf8_lossy(&out.stdout).ends_with("gate: ci ok\n"));
        // Call 1 asks for the run's id, which the pre-fix form of the other reads leaves alone.
        if from > 1 {
            let (out, _) = case(&format!("planted-refused-{from}"), &once, true, refused);
            assert_ne!(
                out.status.code(),
                Some(0),
                "{from}: one read slipped through"
            );
        }
    }
    let (out, _) = case("refused-all", &text, true, (2, 1000));
    assert_eq!(out.status.code(), Some(2), "refused-all: {}", show(&out));
    // The run's record gives the verdict, never the watch: a watch can return before the run ends and
    // can fail over a green run. A recipe that takes the watch's exit is wrong on each of the three.
    let record = &text[text.find("    while :; do\n        state=$(view").unwrap()
        ..text
            .find("    # GitHub can still record a finished job's end")
            .unwrap()];
    let exit = plant(
        &text,
        &[(
            record,
            "    rc=0; gh run watch \"$id\" --exit-status > /dev/null 2>&1 || rc=1\n",
        )],
    );
    for (watch, rc) in [("early\nearly\n", 0), ("fails\n", 0), ("red\n", 1)] {
        let kind = watch.lines().next().unwrap();
        let ended = |name: &str, justfile: &str| {
            let (out, fx) = watched(name, justfile, &jobs(true), (0, 0), watch);
            let state = fs::read_to_string(fx.data.join("state.json")).unwrap();
            (out.status.code(), state.contains("completed"), show(&out))
        };
        let (code, done, out) = ended(&format!("watch-{kind}"), &text);
        assert_eq!((code, done), (Some(rc), true), "{kind}: {out}");
        let (code, done, out) = ended(&format!("planted-watch-{kind}"), &exit);
        assert_ne!(
            (code, done),
            (Some(rc), true),
            "{kind} slipped through: {out}"
        );
    }
    // A run is green with a part skipped or missing: the recipe names the part + fails.
    let names = &text[text.find("    while read -r name; do\n").unwrap()
        ..text
            .find("    if [ \"$rc\" -ne 0 ]; then\n        gh run view")
            .unwrap()];
    let unnamed = plant(&text, &[(names, "")]);
    let full = jobs(true);
    let part = job("guideline fx", true, 30);
    let skipped = part.replace("success", "skipped");
    for (kind, last) in [
        ("skipped", full.replace(&part, &skipped)),
        ("missing", full.replace(&format!("{part},"), "")),
        ("renamed", full.replace("guideline fx", "guideline other")),
    ] {
        assert_ne!(last, full, "{kind}");
        let (out, _) = watched(&format!("part-{kind}"), &text, &last, (0, 0), "");
        assert_eq!(out.status.code(), Some(1), "{kind}: {}", show(&out));
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("ci: run 4242: 0 green jobs named \"guideline fx\", 1 expected"),
            "{kind}: {}",
            show(&out)
        );
        let (out, _) = watched(&format!("planted-part-{kind}"), &unnamed, &last, (0, 0), "");
        assert_eq!(out.status.code(), Some(0), "{kind}: {}", show(&out));
    }
    // A job that never records its end: the bounded re-read gives up with rc 2.
    let (out, _) = case("never", &text, false, (0, 0));
    assert_eq!(out.status.code(), Some(2), "never: {}", show(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("1 jobs without an end time after 5 min"),
        "never: {}",
        show(&out)
    );
}

// Jobs of ci.yml that call a recipe before the shared bootstrap step installs the pinned
// `just` (.github/actions/bootstrap-just), or the whole workflow when that action stops
// verifying the tools.lock row: a runner image's own `just` would otherwise run unpinned.
fn unbootstrapped_jobs(ci: &str, action: &str) -> Vec<String> {
    if !(action.contains("$1==\"just\"{print $4}") && action.contains("sha256sum -c")) {
        return vec!["bootstrap action".to_owned()];
    }
    let mut out = Vec::new();
    let mut job: Option<(String, bool, bool)> = None; // (id, bootstrapped, reported)
    for line in ci.lines().skip_while(|l| *l != "jobs:").skip(1) {
        if let Some(id) = line.strip_prefix("  ").and_then(|l| l.strip_suffix(':'))
            && !id.starts_with([' ', '#'])
        {
            job = Some((id.to_owned(), false, false));
            continue;
        }
        let Some((id, booted, reported)) = job.as_mut() else {
            continue;
        };
        if line.trim() == "uses: $/.github/actions/bootstrap-just" {
            *booted = true;
        }
        let calls = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .windows(2)
            .any(|w| {
                w[0] == "just"
                    && w[1].starts_with(|c: char| c.is_ascii_lowercase() || ['"', '_'].contains(&c))
            });
        if calls && !*booted && !*reported {
            *reported = true;
            out.push(id.clone());
        }
    }
    out
}

#[test]
fn ci_jobs_bootstrap_the_pinned_just() {
    let ci = fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    let action =
        fs::read_to_string(root().join(".github/actions/bootstrap-just/action.yml")).unwrap();
    assert_eq!(unbootstrapped_jobs(&ci, &action), Vec::<String>::new());
    let at = ci.find("  corpus:\n").expect("corpus job");
    let step = "        uses: $/.github/actions/bootstrap-just\n";
    let cut = at + ci[at..].find(step).expect("corpus bootstrap step");
    let planted = format!("{}{}", &ci[..cut], &ci[cut + step.len()..]);
    assert_eq!(
        unbootstrapped_jobs(&planted, &action),
        ["corpus"],
        "a job without the pinned just slipped through"
    );
    let unverified = action.replace("sha256sum -c", "true");
    assert_eq!(
        unbootstrapped_jobs(&ci, &unverified),
        ["bootstrap action"],
        "an unverified bootstrap slipped through"
    );
}

// Tools install inside the project (CLAUDE.md `Execution`: project-local): the toolchain
// default of the justfile + the Kani bootstrap sits under the checkout.
#[test]
fn toolchain_defaults_stay_project_local() {
    let local = |justfile: &str, bootstrap: &str| {
        justfile.contains("TOOLCHAIN := env(\"CKC_TOOLCHAIN\", ROOT / \".toolchain\")\n")
            && bootstrap.contains("BASE=${CKC_TOOLCHAIN:-$PROJECT/.toolchain}\n")
    };
    let text = justfile();
    let bootstrap = fs::read_to_string(root().join("rust/kani/bootstrap.sh")).unwrap();
    assert!(local(&text, &bootstrap));
    let planted = text.replacen("ROOT / \".toolchain\"", "env(\"HOME\") / \".ckc\"", 1);
    assert!(
        !local(&planted, &bootstrap),
        "a toolchain outside the project slipped through"
    );
}

// The verifier canary runs every committed regression: a case file without its row, as a row without
// its file, is a broken set (rc 2), never a shorter run that passes.
#[test]
fn the_canary_names_every_case_file() {
    let s = scratch("canary");
    let from = root().join("rust/verus-canary");
    let verus = s.0.join("verus");
    put_exec(
        &verus,
        "#!/bin/sh\necho 'verification results:: 1 verified, 0 errors'",
    );
    let run = |name: &str, cases: &str, files: &[&str]| {
        let dir = s.0.join(name);
        put(&dir.join("cases.tsv"), cases);
        put(&dir.join("run.sh"), fs::read(from.join("run.sh")).unwrap());
        for file in files {
            put(&dir.join(file), "// case\n");
        }
        let out = Command::new("bash")
            .arg(dir.join("run.sh"))
            .arg(&verus)
            .output()
            .unwrap();
        (out.status.code(), show(&out))
    };
    let head = "case\texpect\tdiagnostic\tupstream_pr\n";
    let (one, two) = ("one\tverify\t-\t-\n", "two\tverify\t-\t-\n");
    let whole = format!("{head}{one}{two}");
    let (rc, out) = run("whole", &whole, &["one.rs", "two.rs"]);
    assert_eq!(rc, Some(0), "{out}");
    let (rc, out) = run("row", &format!("{head}{one}"), &["one.rs", "two.rs"]);
    assert_eq!(rc, Some(2), "{out}");
    assert!(out.contains("two.rs has no cases.tsv row"), "{out}");
    let (rc, out) = run("file", &whole, &["one.rs"]);
    assert_eq!(rc, Some(2), "{out}");
}

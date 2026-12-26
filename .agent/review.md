# Review ledger

Adjudication of judgment-bearing rows (`.agent/law/late.md` `Review`: check set fixed before the diff is read; every row adjudicated; an accepted ruling holds until new evidence reverses it). Rows: `id | lens | check | verdict | evidence`. Verdicts: `open` → `pass` | `fail→fixed <sha>` | `info→deferred` (informational finding, `.agent/deferred.md` row) | `register` (outside the acceptance contract, noted).

Closed ledgers: `.agent/archive/review-rvw.md` (code review of the implementation ahead of the release line of identifier `2`: 31 baseline + 59 lens × module + 31 spec-fit + 143 conformance rows + 47 closing rows; reviewer-1..15, reviewer-20, reviewer-21 + MAIN; 230 + 24 findings, fixes 8b8ae6c9c..a989068f6), `.agent/archive/review-imp.md` (patient-question engine scope: 3 contract `mp` rows, the closing review K-01..K-11, S-01..S-04, G-01..G-04, V-01..V-05, X-01..X-06 + 101 conformance rows; MAIN, the advisor on the security lens; fixes 4af2b5af9, 795a6876b, a7093ff9c, a1fe87152, e1a75f73d, 42dba5fd3), `.agent/archive/review-sc.md` (`.sha256` sidecar on published releases: B-1..B-4, C, CL, A, CS, V, SF, K-1..K-6; reviewer-1 + MAIN, 0 findings), `.agent/archive/review-rev.md` (code review of the implementation for the pre-release + release: 24 baseline + 65 lens × module + 24 spec-fit + 132 conformance rows, reviewer-1..10 + MAIN; fix classes REV-V, C1–C14, D1–D6, T1–T4, S, K), `.agent/archive/review-sup.md` (supersession: consultant + unit reviews SUP1, SUP3, SUP4, visual QA, phase-close lenses A–E, SEC-1..SEC-7), `.agent/archive/review-sec.md` (security review of the release implementation: check set S1–P5 + trace T-M..T-E2), `.agent/archive/review-da.md` (dose-arithmetic: unit reviews DA1, DA2, DA3, phase-close lenses A–E, SEC-1..SEC-7), `.agent/archive/review-cs.md` (condition-scope: unit reviews CS0, CS1, CS2, phase-close lenses CL-A..D, SEC-1..SEC-5, close commit), `.agent/archive/review-nt.md` (numeric-threshold review: C1–C10, S1–S8, G1–G6, V1–V7, K1–K8, N-R1..N-R9, SEC-1..SEC-7), `.agent/archive/review-eso.md` (eso closing review E-01..E-11), `.agent/archive/review-implement.md` (M5 review R-01..R-14, IMPLEMENT close S-01..S-10, U2 C-01..C-04, M5.5 close U5-01..U5-05 — every row adjudicated).

## SEC2 — security review of the implementation ahead of the release line of identifier `2` (contract `.agent/contracts/sec2.md`)

Check set fixed before the manual pass reads code; surfaces, inputs U1–U9 + severity = the contract. A finding row's evidence names severity, `file:line`, red + fix.

| id | lens | check | verdict | evidence |
|---|---|---|---|---|
| S1 | scanner | `just deny`: cargo-deny advisories (fresh RustSec DB) + bans + licenses + sources; which Cargo workspaces it covers (`rust/`, `rust/ckc-kani-harness/`, `rust/ckc-fuzz/`) | open | |
| S2 | scanner | `just secrets`: gitleaks over the full history, the working files + the index; its red input fires | open | |
| S3 | scanner | `just workflows`: zizmor auditor persona, offline + online (`GH_TOKEN`) over `.github/`; each inline ignore still carries a live reason | open | |
| S4 | scanner | `just outdated`: every pin against upstream latest; drift = exposure to defects fixed upstream | open | |
| S5 | scanner | `just shellcheck`: every recipe body + every tracked shell script; each directive still carries a live reason | open | |
| S6 | scanner | `just eslint`: the page script + `tools/*.mjs` under eslint-plugin-no-unsanitized; its red input fires | open | |
| S7 | scanner | `just image-scan`: Trivy over the pinned CI container, HIGH + CRITICAL with a fix, minus `.trivyignore.yaml` (entries unexpired) | open | |
| S8 | scanner | `just kani-advisories`: RustSec over the pinned Kani installer lock | open | |
| S9 | scanner | `just fuzz` (campaign tier): the byte-level readers of `ckc::fuzz::READERS`, a time-boxed run; the reader list against every parser of U1, U6 + U7 bytes | open | |
| S10 | scanner | scanner coverage per stack: Rust, Actions, secrets, shell, JavaScript, container covered?; Prolog (fork, producer, `schema.pl`, KB), Python (tracked `.py`), awk, the npm lock of `tools/eslint`, the Kani + fuzz workspaces — each stack without a committed scanner = a finding (contract rule); a fresh survey for a maintained Prolog security scanner | open | |
| I1 | injection | argv + shell: every `Command::new` in `rust/ckc/src` (37) — argv bytes from U1, U2, U5, U6, U7, U9; option injection (leading `-`, missing `--`); `sh -c` strings; the opener argv; inherited environment | open | |
| I2 | injection | recipes, scripts + CI shell: U3 or U4 bytes (`${{ github.* }}` event data, API JSON, release names, digests) reaching shell code, `eval`, `source`, a `sed` | `awk` | `jq` program, or a lock row that a later recipe executes or fetches; `tools/sb-*`; `ledger-import <log>` | open | |
| I3 | injection | file paths: request path segments → filesystem reads + writes + git pathspecs; snapshot extraction (`git archive` → `tar`: member names, `..`, links); dist member names; manifest row paths (U6); memo keys → file names; render + sign-in file targets; compendium rows → paths | open | |
| I4 | injection | line + table formats: POST fields → `adjudication.tsv` bytes (TAB, CR, LF, NUL, controls, non-UTF-8, row forging, field count); U6 + U7 bytes → the producer protocol + the printed list + answers (a newline or TAB inside an atom forging a statement or a row); memo entries; step-ledger rows; every other TSV the shell writes from data | open | |
| I5 | injection | Prolog: U1, U2, U6 bytes spliced into `swipl -g` goals, into Prolog text the shell writes (patient facts, questions, load files) or into compiled clauses (atom quoting; a data term read as a directive or a goal); ACE text → fork tokens → clause atoms | open | |
| I6 | injection | HTTP response headers: request-derived bytes in the status line + headers (303 `Location`, `Set-Cookie`, `Content-Type`, CSP) | open | |
| I7 | injection | SQL/NoSQL, XML entities, template engines: any driver, XML parser or runtime template engine in the closure (first-party crates + their dependencies, the Prolog side, the node probes) | open | |
| A1 | authz | POST guard completeness: every state-changing route requires session + token + loopback `Host` + matching `Origin` + digest CAS + commit attestation; bypass through method variants, absent | duplicate | case-variant headers, absolute-form targets, HTTP/1.0, pipelining, body-length mismatch; the guard order holds before any body read + any snapshot | open | |
| A2 | authz | cross-site browser attacks: CSRF without the token, DNS rebinding, cross-origin reads (CORS, JSONP, script inclusion of pages), clickjacking, side effects on GET, a cross-site navigation to `/session/…`, `Origin: null` cases | open | |
| A3 | authn | session gate: every route but the sign-in path refuses without the cookie; bypass through path variants (case, percent-encoding, `..`, suffix bytes, query), cookie parsing (several `Cookie` headers, duplicates, spacing, quoting, a name that is a prefix or suffix of another port's name), methods; session fixation + cookies set by another loopback port; the `ui request` seam leaves no session-free route in `serve` | open | |
| A4 | authz | listener scope + local accounts: 127.0.0.1 alone (no `0.0.0.0`, no `::`), port reuse + hijack races; the sign-in file (directory ownership + mode check, file mode, creation race, symlink, stale file of a dead launch), the opener (secret outside argv + environment), the printed fallback address | open | |
| A5 | privilege | local integrity: temp files + dirs (predictable names in shared `/tmp`, symlink-following writes, modes) in `ui/`, `model_cli.rs`, `check/`, `bench/`, the memo store, `.partial` render dirs; ledger candidate + lock file handling; writes through symlinked working-tree targets | open | |
| A6 | privilege | CI: workflow + job `permissions`, fork PRs against secrets + tokens, `pull_request_target` | `workflow_run` absence, cache + artifact poisoning across trust levels, the `ci/**` trigger, scheduled + dispatched jobs' tokens, dependabot PR privileges, runner kind | open | |
| A7 | privilege | privileged local operations: every `sudo`, `systemd-run`, cgroup, cpuset, `nice` | `chrt` or setuid use in recipes, `tools/sb-*` + `ckc bench`: what runs with more privilege than the caller, from which inputs, with which files it trusts | open | |
| A8 | authz | concurrency: connection threads over shared state; ledger lock + CAS races (check-to-write gaps, a lock file or ledger swapped for a link, two servers on one tree), a panic in a connection thread (slot, lock, partial candidate left), thread cap exhaustion by a local process | open | |
| T1 | token | generation of the form token + the launch session: entropy source, length, per-process uniqueness, the two never equal | open | |
| T2 | token | handling: comparison; placement (hidden field, cookie attributes `HttpOnly`, `SameSite`, `Path`, name per port); leakage (`Referer` under `same-origin`, logs, static render, error bodies, caching, browser history of `/session/…`, the sign-in file after use); lifetime, rotation + invalidation at restart | open | |
| C1 | crypto | hardcoded secrets + key material in the tree + history (S2 + a manual grep with a planted control); `docs/allowed_signers` holds public keys alone | open | |
| C2 | crypto | algorithms in security roles: custody + release + bundle digests, memo keys, BagIt manifests, the sidecar, git SHA-1 commit ids in custody, md5 in `bump-tool`, hashes keyed on adversarial input (clause index fold, std `HashMap` seeds) | open | |
| C3 | crypto | randomness: token, session, nonces, temp + candidate names (OS CSPRNG against time | pid | counter where a guess matters) | open | |
| C4 | crypto | transport + certificate checks: every download + API call (no `-k` | `--insecure`, `https` enforced across redirects, `--fail`), cargo | rustup | git | npm transport, advisory + Trivy DB fetches, the browser probes' network reach | open | |
| C5 | crypto | signatures: release tags (SSH signing, `docs/allowed_signers`, the verification steps of REFERENCE § Releasing), what binds the archive to the tag (notes line, sidecar), what a consumer can check + what stays unsigned | open | |
| E1 | deserialization | HTTP parsing: request line, header + body limits, slow | idle | half-closed clients against the 32 slots + deadlines, percent + form decoding (invalid UTF-8, `+`, overlong), `Content-Length` overflow | sign | duplicates, `Transfer-Encoding` | open | |
| E2 | eval | Prolog load + call: files the shell or the producer consults (code) against bytes it reads as terms; what runs when a consumer loads the shipped KB + `schema.pl` by the published recipe (directives, `initialization`, expansion hooks, operators, flags); `call/N`, `=..`, `assert` over data in the producer + the recipe; reader options over U6 bytes | open | |
| E3 | deserialization | other parsers over untrusted bytes: jq + JSON in recipes, ledger + TSV readers, tar + gzip extraction (options from data, bombs), the probes' CDP JSON, manifest + list + answers readers (U6, U7), memo entries, `gh` JSON in `just ci`, compendium catalogs | open | |
| E4 | eval | page script DOM sinks: `innerHTML`, `insertAdjacentHTML`, `document.write`, `eval`, `Function`, string timers, `location` | `href` assignment fed by page data | open | |
| E5 | deserialization | resource bounds on untrusted data: term + number size, nesting depth against the stack (connection threads at 2 MiB), allocation from a length field, decompression, integer overflow (release profile `overflow-checks`), the producer's limits (stack, tables, one deadline) + the kernel's bounds → `indeterminate`, never a verified wrong answer | open | |
| E6 | eval | memory safety: each `unsafe` line of the first-party crates (11), FFI + `libc` calls, `transmute` | raw pointers | `from_utf8_unchecked`; the release profile's panic + overflow settings | open | |
| H1 | raw-HTML | renderer contexts: every corpus, ledger + request byte in element text, quoted attributes, `<title>`, `<pre>`, `<style>` | `<script>`, comments, `data-w`, `id` + fragment names — the escape set per context; the sign-in page | open | |
| H2 | raw-HTML | link targets: every `href` built from data (gid, docid, region, commit, source assets, supersession urls, citations): scheme allowlist (`javascript:`, `data:`, `file:`), traversal, attribute breakout, `target` | `rel` | open | |
| H3 | raw-HTML | refusal + error responses: request bytes or internal causes echoed in 4xx | 5xx bodies or headers; the cause that `ckc ui serve` prints on its terminal | open | |
| H4 | raw-HTML | response hardening on every response kind (pages, assets, 303, refusals, the session answer): `Content-Type` + charset, `nosniff`, CSP coverage (`default-src`, `script-src` hash, `style-src`, `form-action`, `base-uri`, `frame-ancestors`), `Referrer-Policy`, `Cache-Control`; source assets served from the corpus (PDF, images: type + disposition + sniffing) | open | |
| H5 | raw-HTML | static exports + generated documents: `ckc ui render` pages (escaping, script policy over `file://`), README-dist, release notes + `release-kb` output built from data | open | |
| H6 | raw-HTML | terminal output: untrusted bytes (request data, corpus text, producer output, file names, catalog rows) printed to an operator's terminal or a CI log (escape sequences, hidden characters; `display.rs`) | open | |
| R1 | ssrf | outbound requests from the server or the shell: network clients in `ckc`, git remote helpers | `-c` options | `--remote` from data, the opener's target, `ckc compendium probe` | open | |
| R2 | ssrf | recipes + scripts fetching URLs read from network responses or data: host + scheme constraints, redirects; manifest `source` URLs + supersession urls handed to readers | open | |
| D1 | exposure | server + command output: stderr | stdout (request bodies, token, session, reviewer data, patient facts), error detail (paths, internal errors) in responses | open | |
| D2 | exposure | responses + files exposing data beyond the reviewed corpus (`.git`, working-tree files, other guidelines' unpublished ledgers); token | session in cached or static output; modes of files that hold patient facts, decisions or the session | open | |
| D3 | exposure | release archive: intended members only; no local paths, account or host names, mtimes, uid | gid; reviewer names + comments shipped only as the form states | open | |
| D4 | exposure | CI logs + artifacts: tokens printed, uploaded artifacts, retention, the static binary's embedded paths | open | |
| D5 | exposure | tracked records: committed logs, run records, benchmark reports, fixtures + archives carrying local paths, account names, host names, e-mail addresses, environment dumps or tokens beyond the published author identity | open | |
| P1 | supply-chain | Rust closure: vendored + locked sources, deny sources, build scripts + proc-macros executed at build, allowlist law, yanked crates; the Kani + fuzz workspaces (crates.io by lock checksum) | open | |
| P2 | supply-chain | toolchain + runtime downloads: every fetched artifact pinned by sha256 before execution (rustup + components, Verus, z3, node, chrome, Kani bundle, swipl source, just, gitleaks, zizmor, ShellCheck, Trivy, cargo tools); npm install (`npm ci --ignore-scripts`, lock integrity); the trust root of each pin-update recipe | open | |
| P3 | supply-chain | CI: actions pinned by commit SHA, container by digest, apt packages, cache keys + restore paths, dependabot config (actions + npm, cooldown), the `bootstrap-just` action | open | |
| P4 | supply-chain | our distribution: archive integrity + authenticity (sidecar, BagIt manifests, determinism, signed tag, DOI), consumer verify + load instructions, tar member safety (relative paths, regular files, no links or devices, modes), `just release-kb` (the checkout it packs, the tag it names) | open | |
| P5 | supply-chain | gate browser + node: `--no-sandbox` Chrome over rendered pages, network reach during the probes, pinned versions, the ESLint package closure that runs in the gate | open | |
| P6 | supply-chain | repository + account controls (GitHub settings read through the API): protection of `main` + release tags, who can push, Actions settings (fork-PR approval, default token permission, allowed actions), secret scanning + push protection, vulnerability reporting, `SECURITY.md` | open | |
| P7 | supply-chain | program resolution + load paths: how `ckc` finds `swipl`, `git`, `tar`, the opener + its own Prolog sources (PATH order, relative paths, the working directory, a file planted beside the corpus); the SWI-Prolog flags that stop user init files (`-f none -F none`) on every spawn; git config + attributes read from the served repository | open | |

### Trace — untrusted input → sinks (validator `rg -c '\| unknown \|'` → 0)

| id | input | sinks reached (`file:line`) | guards (`file:line`) | verdict |
|---|---|---|---|---|
| T-M | U1 request method | | | unknown |
| T-P | U1 request target: path segments (gid, docid, page + asset names, `/session/…`), query, fragment, absolute form | | | unknown |
| T-V | U1 HTTP version + framing (request line bytes, CRLF | LF, pipelining, keep-alive) | | | unknown |
| T-H | U1 `Host` header | | | unknown |
| T-O | U1 `Origin` header | | | unknown |
| T-K | U1 `Cookie` header(s) | | | unknown |
| T-L | U1 `Content-Length`, `Transfer-Encoding`, `Content-Type`, every other header the server reads | | | unknown |
| T-B | U1 body bytes (size, encoding, form decoding) | | | unknown |
| T-F1 | U1 POST field: token | | | unknown |
| T-F2 | U1 POST field: verdict | | | unknown |
| T-F3 | U1 POST field: reviewer name | | | unknown |
| T-F4 | U1 POST field: comment | | | unknown |
| T-F5 | U1 POST fields: subject + ledger digests | | | unknown |
| T-F6 | U1 POST field: commit | | | unknown |
| T-F7 | U1 POST fields: unknown names, duplicates, missing | | | unknown |
| T-C | U1 connection behavior: slow, idle, many, half-closed, reset | | | unknown |
| T-S | U1 stdin lines of `ckc ui serve` (Enter reruns the opener) | | | unknown |
| T-G1 | U5 HEAD commit + tree read by the snapshot (`git ls-tree`, `git archive`) | | | unknown |
| T-G2 | U5 working-tree ledger overlaid on the snapshot + the lock file beside it | | | unknown |
| T-G3 | U5 posted commit: existence, ancestry, archive-at-commit derivation | | | unknown |
| T-K1 | U2 passage + coverage text → pages | | | unknown |
| T-K2 | U2 ACE + alignment rows → pages + page script | | | unknown |
| T-K3 | U2 vocabulary rows (reading words, judgment words, supersession url + citation + date) → pages, hrefs, `data-w` | | | unknown |
| T-K4 | U2 ledger rows (reviewer, comment, commit) → pages, `ckc check`, dist labels | | | unknown |
| T-K5 | U2 gid | docid | asset names → hrefs, paths, argv, element ids | | | unknown |
| T-K6 | U2 compiled Prolog → pages + shipped KB + consumer load | | | unknown |
| T-K7 | U2 `rights.tsv` + manifest URLs → README-dist + consumers | | | unknown |
| T-N1 | U3 downloaded artifacts → execution | | | unknown |
| T-N2 | U3 upstream metadata (JSON, redirects, text) → shell + lock rows + reports | | | unknown |
| T-N3 | U3 advisory + vulnerability DBs → `just deny`, `kani-advisories`, `image-scan` | | | unknown |
| T-N4 | U3 npm registry → `tools/eslint/node_modules` → `just eslint` | | | unknown |
| T-N5 | U3 `gh` API answers → `just ci` verdict + step-ledger rows | | | unknown |
| T-E1 | U4 PR + push content (code, refs, titles, branch names) → CI jobs | | | unknown |
| T-E2 | U4 caches + artifacts between jobs | | | unknown |
| T-E3 | U4 dependabot PRs (actions, npm) → `main` | | | unknown |
| T-Q1 | U6 manifest rows: paths + payload names | | | unknown |
| T-Q2 | U6 document + patient-fact bytes → admission, the producer's load, the enumerator | | | unknown |
| T-Q3 | U6 question bytes → the producer's goal + the kernel's evaluation | | | unknown |
| T-Q4 | U6 another engine's list (`model-check`) → the comparison + the printed list | | | unknown |
| T-R1 | U7 producer stdout: lists, answers, the warm protocol's frames | | | unknown |
| T-R2 | U7 producer stderr, exit status, time + memory behavior | | | unknown |
| T-D1 | U8 archive members on extraction + the sidecar + the tag (consumer side) | | | unknown |
| T-D2 | U8 the loading recipe: what runs on consult + on a query | | | unknown |
| T-X1 | U9 compendium catalog bytes → `.agent/compendium.{md,tsv}`, `.agent/queue.md`, argv, URLs | | | unknown |

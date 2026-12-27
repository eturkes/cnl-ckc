# SEC2 — security review of the implementation ahead of the release line of identifier `2` (contract)

Request (user, MAINTAIN, Tasks MNT): security review of the implementation — threat surface from spec `Intent` + `Artifacts`; the committed scanners run (a stack without one = a finding); a manual pass over remotely reachable code on a check set fixed before reading = the `.agent/review.md` rows, committed before the pass reads code: each untrusted input traced to every sink it reaches, against the repo's own validation + auth patterns. Each finding = severity + `file:line` + a red test or repro; every finding above informational fixed; the rest → `.agent/deferred.md` rows with an acceptance check. Gate green at every scoped commit. MAIN alone: no part goes to a Claude or GPT teammate (the request body outranks `rust.md` kernel unit flow + `ops.md` Unit contracts: no `consultant`, `tester` or `reviewer`); a part MAIN's own safeguards stop → the hand-off of the host file (`agy`), named in the close.

Baseline = the closed review `.agent/archive/review-sec.md` (contracts `sec`, `sec7`; code at 297a677b). Its verdicts are leads: every row is adjudicated again on today's code. Surfaces new since then: the session gate, connection threads + lingering close, the ledger lock (`pdl`), per-guideline staging (`rsm`), review bundle v3 (`vbd`), the supersession links (`sup4`), verified statements (`ckc v1 model` | `model-check`, the warm producer, `contract::wf_*`), `ckc obligations` + `ckc v1 combination-check`, the run memo, `ckc compendium`, `ckc bench` + `tools/sb-*`, `just release-kb` + the sidecar + signed tags, the scans ShellCheck | ESLint | Trivy | kani-advisories, the fuzz workspace, the weekly CI jobs, the npm lock of `tools/eslint`.

## Threat model

Trust model (request): env vars + CLI flags = trusted; the server = the enforcement boundary; framework auto-escaping holds outside raw-HTML sinks — no framework here: the kernel renderer's escaping is itself under review. Repo code, recipes + tests = trusted. Committed corpus data = trusted origin carrying third-party bytes → every byte value stays admissible data at render + emission sinks. A file that a trusted flag names = data: its bytes carry whatever its producer put there (a patient record's text, another engine's list).

Assets:
- AS1 ledger integrity: `guidelines/<id>/audit/adjudication.tsv` rows = the audit record; a forged, altered or dropped verdict = a false audit claim reaching the release labels.
- AS2 release + KB integrity: the archive, its sidecar + signed tag, `release-manifest/`, compiled Prolog + `guidelines/schema.pl` = what consumers load.
- AS3 host integrity: code execution or file writes on a reviewer's, developer's, CI or consumer's machine.
- AS4 gate integrity: pinned toolchain + verifier + scanners + the run memo (supply chain of every green claim).
- AS5 confidentiality: secrets (CI tokens, git + signing credentials, the session + form token), reviewer names + comments before publication, patient facts handed to `ckc v1 model`, local paths + account names.
- AS6 answer integrity: a list or answer that `ckc v1 model` | `model-check` prints = the well-founded model of the admitted composition; a wrong accept reaches a clinical decision.

Untrusted inputs:
- U1 HTTP to `ckc ui serve` (127.0.0.1): any local process or account (raw TCP), any web origin through the reviewer's browser (cross-site GET/POST, DNS-rebound hostnames, framing, cookies set from other loopback ports).
- U2 third-party bytes inside committed data: passages, coverage rows, ACE, alignment rows, vocabulary rows (reading words, supersession url + citation + date), ledger rows written through U1 or merged from a colleague's clone.
- U3 network responses read by recipes: downloads (`just tools`, `just swipl`, `rust/kani/bootstrap.sh`, `just fuzz`), upstream metadata (`just outdated`, `bump-*`, `just ci`'s `gh` reads), advisory + vulnerability DBs (RustSec, Trivy), the npm registry.
- U4 CI events: push + PR content (fork PRs), dependabot PRs (actions + npm), caches + artifacts between jobs, scheduled + dispatched runs.
- U5 git state read by the server: HEAD, posted commit ids, the working-tree ledger overlaid on the HEAD snapshot.
- U6 patient-answer inputs: the bytes of each file a manifest row names (documents, patient facts), the question, another engine's list (`model-check`), the same through `contract::wf_load` | `wf_call`.
- U7 the producer: every byte SWI-Prolog writes (lists, answers, the warm `serve` protocol), its exit, time + memory behavior.
- U8 the published archive on the consumer's side: tarball, sidecar, tag, notes, the loading recipe of REFERENCE (what a consumer verifies + what runs on load).
- U9 catalog bytes read by `ckc compendium merge | probe | apply`.

Remotely reachable code (the manual pass): `rust/ckc/src/ui/**` + the kernel K5 renderer, session gate, guard chain + ledger CAS it calls; the page script in the reviewer's browser; recipes + scripts reading U3 (`justfile`, `rust/kani/bootstrap.sh`, `tools/**`); `.github/**`; the shipped artifacts a consumer extracts or loads (`ckc dist build` output, compiled Prolog, `guidelines/schema.pl`, the loading recipe). Reachable through data, same pass: the patient-answer path (`model_cli.rs`, `model_producer.pl`, the `wf_*` + `mc_*` shell seams), the readers of `ckc::fuzz::READERS`, the memo.

Sink inventory at SEC2-1 (denominators of I1, I3, A4, D2): `rg -n 'File::create|fs::write|OpenOptions|\.rename\(|fs::rename|set_permissions|create_dir|remove_(file|dir)|symlink_metadata|TcpListener::bind|fs::copy|hard_link|symlink\(' rust/ckc/src` = 233 lines (`ui/` 46: request.rs 12, corpus.rs 9, pages.rs 7, open.rs 6, intake.rs 5, fresh.rs 5, serve.rs 1, common.rs 1; `model_cli.rs` 15; `check/memo.rs` 10; `bench/` 29); `rg -n 'Command::new' rust/ckc/src` = 37 spawns in 20 files (`ui/corpus.rs` 4, `ui/open.rs` 1, `model_cli.rs` 2, `check/process.rs` 7); env reads = 12 (`BROWSER`, `CKC_JOBS`, `CKC_MEMO`, `CKC_MODEL_DEADLINE_S`, `DISPLAY`, `PATH` ×2, `SWIPL`, `WAYLAND_DISPLAY`, `WSL_DISTRO_NAME`, `XDG_RUNTIME_DIR`); one listener (`ui/serve.rs` `TcpListener::bind((Ipv4Addr::LOCALHOST, port))`), no other socket type; `unsafe` in first-party sources = 11 lines (census = row E6).

Ruling law: a limit counts as ruled only where a user ruling anchors it (spec `Decisions` or an archived record naming the user); an adjudication resting on an unanchored limit = a finding at its real severity + an `AskUserQuestion`. Scanner-coverage rule (fixed before the census, as contract `sec`): a stack without a committed scanner = informational → `.agent/deferred.md` row, unless the manual pass finds a defect in that stack that a scanner would catch — then that scanner joins the gate as the fix's acceptance check.

## Severity

- critical: code execution or arbitrary file write on a reviewer, developer, CI-with-credentials or consumer host from untrusted input, no user action.
- high: a forged, altered or suppressed ledger verdict, release member or KB clause from untrusted input without the session + token; a wrong list or answer printed as verified (AS6); arbitrary file read through the server; a substituted download passing its pin.
- medium: a high impact gated on one user action (a click on an attacker page) or a local-account position; a pin row written from network data that an attacker on the path controls; patient facts or an unpublished decision readable by another local account.
- low: a defense-in-depth gap with a constrained attack path (a web page or local process stalling the loopback server, a hardening header whose attack another control already blocks, local-path leaks).
- informational: hardening without a demonstrated attack path; a documented, ruled design limit.

## Tier

Server, session, guard, ledger + patient-answer fixes = kernel-tier rigor (no downstream re-check): a red test seen failing on the unfixed revision (revision + command in the commit body), mutation credit for tests pinning already-passing behavior. Recipe, script + CI fixes = data tier: a `recipes.rs` case or a repro + `just workflows` | `just shellcheck`. Docs = consistency pass.

## Gate identity

Each scoped commit: the fast gate of the steps it reaches (`ops.md`), then the full gate on that commit (`just ci sec2-<n>`; a text-only commit = its fast-gate row + the `main` push's run). Close: the full gate green on a clean tree; every `.agent/review.md` row adjudicated; ledger → `.agent/archive/review-sec2.md`, this contract → `.agent/archive/contracts/sec2.md`.

## Units

- SEC2-1 this contract + the check set + the seeded trace table (`open` | `unknown` rows), committed before the manual pass reads code.
- SEC2-2 scanners (rows S*) + the per-stack coverage census + the survey for a Prolog scanner.
- SEC2-3 manual pass: every row + every trace row adjudicated in `.agent/review.md`.
- SEC2-F<n> one fix a finding or a finding class (red first), each on its own gate.
- SEC2-C close: residual rows → `.agent/deferred.md`, ledger + contract archived, rules upkeep, Tasks MNT → `Queue` next.

## Rulings

(none yet)

## Findings

Per finding: id, rows, severity, `file:line` (at 4044924c9), red (test | repro + rc), fix, acceptance check.

- F2 (R1, T-X1; low) `ckc compendium probe <evidence> <report>` handed each report row's URL to curl whatever its scheme: `rust/ckc/src/check/compendium/probe.rs:232–251` takes the rows of `Report::read` (`merge.rs:19–52`: cell count alone), which the table's http(s) law (`mod.rs:323`) never read, → `fetch` `probe.rs:70–85` (curl without `--proto`). Repro: a `file://` row → rc 0, evidence row `error(0) … 19` (19 bytes of a local file read), the URL then sent on to the text proxy. Red: `a_probe_asks_web_addresses_alone`, `a_redirect_stays_on_the_web` (curl followed a web page to an FTP address). Fix: a row without `http(s)://` stops the probe before its first request; curl `--proto =http,https --proto-redir =http,https`. Accept: `cargo test -p ckc --lib compendium` + suite `compendium`.
- F5 (H6, I4, T-X1; low) control bytes of a harvest report + of a server's content type reached the operator's terminal + the evidence file: `merge.rs:19–52` (no character law; `finish` `merge.rs:245–257` prints a refused row whole) + `probe.rs:104–111`, `217–225` (a tab inside `%{content_type}` moved the `final` cell). Repro: a title holding `ESC ] 0 ; pwned BEL` → those bytes on the stdout of `ckc compendium merge`; a header `text/html ESC [31m RED BEL TAB x` → evidence `type` with the raw bytes, `final` = `x`. Red: `a_report_holds_no_control_character`, `a_server_writes_its_own_cell_alone`. Fix: a record holding a control character beside its tabs = `not a record` (its bytes unprinted); the content type = the middle cell whatever its tabs; a control character in an evidence cell → a space. Accept: as F2.
- F4 (A8, E1, T-C; low) a local process held the reviewer server's 32 connection slots with connections that owed no page, at no cost to itself: `rust/ckc/src/ui/serve.rs:268–287` (a slot taken before the accept + kept until its handler ends), `:225–235` (10 s to read a request, a fresh 10 s to write a refusal), `:199–212` (the 1 s drain). Repro (01e05ba4b, loopback, fixture site; signed-in page alone 0.06–0.11 s): 32 silent connections → 11.07 s; 64 clients that reconnect silent → every page 14.0–14.5 s over 45 s; clients that send a whole request without a session, then neither read nor close: 40 → 0.96 s, 120 → 3.02 s; the same from sockets with the smallest receive buffer where the default send buffer is under the refusal's 12 KB (`net.ipv4.tcp_wmem` 4096 in a network namespace): 40 → 10.10 s. A web page holds no slot (a browser sends its request whole + a cross-site request carries no session, so each of its connections ends at once: argued, not measured). Red: `idle_clients_past_the_cap_leave_a_request_answered_at_once`, `lingering_clients_past_the_cap_leave_a_request_answered_at_once` (suite `ui_socket`; on 01e05ba4b + the two tests: no answer within 3 s, both). Fix: `Idle` = the connections without a signed-in request in hand (the request being read, a refusal's write, the lingering close), oldest first; the loop accepts first, then takes a free slot or shuts the oldest stay once it is >= 50 ms old (the grace: with 10 ms | 0 ms a flood made the server drop 13 of 44 | 38 of 43 of the reviewer's own requests behind 64 clients). After (`.agent/archive/bench/ui-slots`): 32 silent → 0.01 s; 40 | 120 lingering → 0.02 | 0.01 s; the small send buffer, 40 | 120 → 0.01 | 0.02 s; 64 reconnecting clients (597 connections a second) → 59 of 59 pages answered, median 0.07 s, max 0.11 s. Accept: suite `ui_socket` (13 tests) + that script's `hold` + `window` modes.
- F7 (A8; informational, the residual of F4) above the drain rate of 32 stays per 50 ms the kernel's accept queue (128) fills and a connect waits out its retry: 400 | 1,000 reconnecting silent clients (616 | 671 connections a second) → every page answered, median 0.24 s, max 4.36 | 2.29 s (`ui-slots flood`). A process that keeps up 600 connections a second = a load on the host like any other that a local account can cause; a server that reads every request without a thread (an event loop) = the fix. → `.agent/deferred.md` "Reviewer server under a connection flood".

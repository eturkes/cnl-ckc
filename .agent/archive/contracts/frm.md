# frm — a decision submitted from a browser reaches the ledger (contract)

Find of unit `ldg` (consultant-48), confirmed here: every page answers under `Referrer-Policy: no-referrer`. A browser then posts the decision form with `Origin: null` (Fetch § append a request `Origin` header: for a request that is neither GET nor HEAD, "no-referrer" → "Set serializedOrigin to `null`"), + the kernel's Origin guard answers 403 "The request was refused …" (`handle_post`, first step). So `ckc ui serve` could record no decision from a browser since its first version (be0aaa38d); every test wrote its `Origin` header by hand. The project holds no decision yet; the author's review (spec Tasks PR8) depends on this path → ahead of `ldg`, whose refusal page a browser could not reach either.

## Tier

`shell`: one header value in `rust/ckc/src/ui/request.rs`; the kernel's guards stay as they are. MAIN alone; the header is a protection → `advisor` with unit `ldg`.

## Design

- D1 `Referrer-Policy: same-origin` on every answer: the browser names the site to the site itself + sends nothing to another one (as before: the commit + source links). The form's origin is its own → `Origin: http://127.0.0.1:<port>`. Every answer rather than the pages with a form: one value, no page classes in the shell. The sign-in address (`/session/<secret>`) answers 303, so it is no page + never a referrer.
- D2 The Origin guard keeps refusing `null`: a sandboxed frame or a `file:` page of another party sends it.
- D3 `tools/ui-decision-probe.mjs`, last step of `just mobile`: `ckc ui serve` over a fixture repository, sign-in by the printed address, the form filled + its button clicked in the pinned browser → the document page again + one ledger row. Red input in every run: the same page answered under `no-referrer` → 403 + no ledger.

## Predicates

- P1 The probe passes; over the program before this unit it reports the refused decision, rc 1.
- P2 Every answer kind of `ui_socket` `hardened` carries the policy; its hand-written foreign + `null` origins stay 403.
- P3 The goldens change in that header line alone (121 responses, `.agent/archive/migrations/frm-repin.py`); the frozen generations replay (`ur_ui` P7, `id2_unit` P1).
- P4 Firefox + Safari follow the same standard text; the project pins Chromium alone → unmeasured there.

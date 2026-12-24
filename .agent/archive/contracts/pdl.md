# pdl — a decision conflicts with its own document's decisions alone (contract)

Row: `.agent/deferred.md` "Per-document ledger conflict scope" (scale review item 16). Tier: `kernel` (K5: `ckc-spec/src/ui.rs`, `k5_post`, `k5_document`, `k5_model` + the generated copy proofs), shell `ui/{intake,request}.rs`.

Defect: a document page carries `ledger_sha256` = the digest of the guideline's whole decision ledger; the POST guard + the write-time compare-and-swap refuse (409) once ANY document of the guideline got a decision after the page was rendered → two clinicians on two documents of one guideline cannot both record.

## Design

- D1 the decisions of a document = `own_rows(ledger, id)`: the ledger's data rows (`raw_rows`) whose first tab field = the docid, in file order, each followed by LF. New spec fn + exec binding `ui_own_rows(ledger, docid)` with that `ensures`, no precondition.
- D2 their digest (shell, sha256 like every digest here) = `absent` where `own_rows` is empty (no ledger, or no row of that document), else the 64 hex digits of sha256(own_rows). It binds the ordered full history of the document, comments, stale decisions + ties included; it is a claim about ledger rows, not about what a reviewer looked at.
- D3 render model: `Document.decided` = that digest; the form's hidden field `ledger_sha256` (name + place unchanged) carries `d.decided`; `Guideline.ledger_digest` goes.
- D4 POST model: `PostDocument.decided` = the same digest over the ledger the snapshot overlays; guard `f.ledger != d.decided` → 409, at the old guard's place in the chain. `PostGuideline.ledger_digest` stays the whole file's digest (`absent` without a file) = `Prepared.expected_ledger`.
- D5 one lock over a whole decision: a POST whose path names a document takes that guideline's `LedgerLock` before it reads HEAD, the ledger or anything else it judges by, + holds it past the rename → cooperating writers (threads + processes) decide one after the other, each on the ledger the one before left; no second kernel call. The requests that the gate refuses (host, method, session) take no lock; a lock that cannot be had (no `audit/` directory, an unwritable one) leaves every refusal as it is + turns a decision that would be written into the 500 of a failed ledger write.
- D6 the compare-and-swap stays the last step before the rename, now against a writer that ignores the lock (an editor, a checkout): the file's digest differs from `expected_ledger` → 409 whatever document changed, nothing written. The window between that read + the rename stays open to such a writer, as today; docs/REFERENCE.md says when to edit a ledger by hand.
- D7 copy: the 409 text says `The decisions on this document changed after this page was loaded. The decision was not recorded. Open the document page again and check the current state.` (was: `Another decision was recorded for this guideline before this one. …`): true of an added, an edited + a removed row.
- D8 docs/REFERENCE.md § Releasing told the reader to add a colleague's rows below the ledger's rows, which the ledger grammar refuses (rows sort by document id, then date) → merge + sort, while no reviewer site runs on that checkout.

## Predicates

- P1 two pages rendered from one ledger state (absent | rows of other documents | rows of both), POSTs for two different documents, in turn: 303, 303; the ledger's bytes = the old ledger with each submitted row inserted once at the place the grammar gives it (after every row whose (docid, date) is not greater), every earlier row byte for byte.
- P2 a POST from a page rendered before a change to the SAME document's rows → 409, ledger bytes unchanged: a row added; a row's comment alone edited; a row removed.
- P3 the same two while the POST waits for the lock: a writer under the lock installs a row of another document → 303 + the exact bytes of P1 over the new ledger; of the same document → 409, the writer's bytes kept.
- P4 a ledger that is invalid once the lock is free (a row out of order, bad encoding, a symlink, a directory) → 500, its bytes unchanged.
- P5 a form whose value differs from the document's digest (the whole file's digest, another document's, `absent` where the document has rows, hex where it has none) → 409; a value outside the grammar stays 400.
- P6 the page of a document whose decisions did not change keeps its bytes when other documents get decisions, except the guideline-wide reviewer names (`latest_name`, `roster`).
- P7 the refusals keep their order (R84) + bytes; a fixture page differs from the pre-unit page in the field's value alone, the 409 page in the copy alone.
- P8 two POSTs sent together for two documents: both 303, both rows, with threads of one server + with two processes; no `.adjudication` file left behind.
- P9 `just verify` 0 errors, 0 warnings; copy registry size unchanged; trust-audit: the new binding has no precondition.

Tests: `ui_socket` (P1, P2, P8 over HTTP = the row's acceptance), `ui_lock` (P3, P4), `ui_fixtures` (P5, P7); blind `tester` suite over the public commands (`ckc ui request`, `ckc ui serve`).

## Rulings

- consultant-41 (contract review, base c0584feff): sound 1, flawed 3, missing 1. Its first draft asked the kernel twice (the second time under the lock) → an amended HEAD between the snapshot + the lock could record against a commit off the line → its alternative adopted: the whole decision under the lock (D5; its cost, serialized refusals + a changed staging probe in `ui_socket`, accepted: a decision takes ~1 s). Exact-bytes insertion, comment-only edit + removal, the sorted newcomer row, a ledger that is no regular file, the copy of an edit → P1–P4, D7; its finding on § Releasing → D8.

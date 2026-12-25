# ldg — a decision's name + comment hold no hidden control character (contract)

Row: `.agent/deferred.md` "Review ledger hidden characters". Kernel unit (a text grammar in the spec + the kernel): consultant-48 before code, a diff-blind `tester`. Its blocker = unit `frm` (before it, no browser reached the form's checks).

## Before

- `check::text_clean(s)` = every byte `>= 0x20` + `!= 0x7F`. Two laws use it: the ledger row's `reviewer` + `comment` (`check::parse_decision` → `ckc check`, the pages' intake of a ledger, custody) and the posted form's (`ui::parse_fields`).
- So C0 controls + DEL are refused; a C1 control (U+0080–U+009F; U+009B opens a terminal escape sequence) + a bidirectional control (U+202A–U+202E, U+2066–U+2069) are recorded, + the release publishes the ledger. Unit `dsp` refuses the same 41 characters in every other text `ckc` reads.
- A form refused for its text gets the page of every malformed form, which names no cause; the comment field is a `<textarea>`, so Enter posts CR LF + gets that page.

## Laws

- L1 `text_clean(s)` = every byte `>= 0x20` + `!= 0x7F`, and no hidden character starts anywhere in `s`: `C2 80..9F` | `E2 80 AA..AE` | `E2 81 A6..A9`. Bytes, not characters: the form's fields (`form_pairs`) + the ledger readers of `ckc` (`v1_cli::review_src`) hold UTF-8, where `C2` + `E2` are lead bytes alone → a pattern match = the character. A caller of the library can pass other bytes: the law stays total there + claims nothing about characters.
- L2 One spec function for both callers. Ledger: `ledger row <n> reviewer` | `ledger row <n> comment`, as for DEL (a tab splits the row: `field-count`). Form: the details `ui: verdict: invalid reviewer` | `ui: verdict: invalid comment`, status 400, in the same place of the guard order, nothing written.
- L3 The page of a refused name or comment says what to change: `invalid_form_copy(detail)` = C-name for the whole detail `ui: verdict: invalid reviewer` (an empty name included), C-comment for `ui: verdict: invalid comment`, else the copy of before (an unknown field named like a detail keeps it: the comparison takes the whole detail).
  - C-name: "The reviewer name is empty, or it holds a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the name again, and submit the decision again."
  - C-comment: "The comment holds a line break, a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the comment again on one line, and submit the decision again."
  - Both = rows 298 + 299 of `copy_table!`, so the copy gate's theorem covers them. No promise that Back keeps the typed text: a browser decides that.

## Predicates

- P1 For every code point c outside the C0 controls + DEL: a name or comment of c alone + between neighbours whose bytes share lead or continuation bytes (`é → 法 €`) is refused iff c is one of the 41. U+00A0, U+00AD, U+200B–U+200F, U+2028, U+2029, U+202F, U+2065, U+206A pass (Persian + Indic spelling needs U+200C + U+200D, mixed-direction names U+200E + U+200F).
- P2 An otherwise accepted post whose name or comment holds one of the 41, a C0 control or DEL → 400 + the page of L3; `audit/adjudication.tsv` neither created nor changed, no candidate or lock file left; the same post with that character taken out (the rest of the name nonempty) → 303 + the row.
- P3 The guard order stays: origin 403, content type 400, body 400, form 400 (UTF-8 + pairs, missing, duplicate, unknown, verdict, name, comment, review digest, ledger digest, commit), token 403, …; a form with several faults answers the first. So a C1 name beside a wrong token answers 400 now, 403 before.
- P4 `ckc check` + the pages refuse a ledger row that holds one of the 41 in the name or the comment, with the byte-exact line that DEL gives at that place.
- P5 Every other answer keeps its bytes: of the fixtures, the 12 `verdict-field-grammar` answers with those details change in the copy sentence, + `c1-valid` becomes the answer of `reviewer-del` (P3); every ledger fixture keeps its verdict; the repository holds no committed ledger yet.
- P6 The copy gate passes (`copy_ok` over 300 rows, `copy_registry`), `verify` 0 errors, no new trusted item but the spec's own lines.
- P7 In the pinned browser: a comment of two lines → the refusal page with C-comment, no ledger (`tools/ui-decision-probe.mjs`).

## Out

- A comment of several lines (the ledger = one row a line): the copy asks for one line.
- Other invisible characters (U+200B, tags, variation selectors): they move no text + obey no terminal; dsp's ruling draws the same line.
